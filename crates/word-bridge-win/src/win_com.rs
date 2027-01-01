//! Implementasi Windows: worker thread STA tunggal (`COINIT_APARTMENTTHREADED`) dan `IDispatch` late-binding ke Word.
//! File ini hanya dikompilasi pada `cfg(windows)` (`win_com` dipanggil dari `lib.rs`).

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use sitasirs_csl_engine::{ParagraphFormatSpec, RichSpan, plain_text};
use sitasirs_word_protocol::{
    FieldInsertionSpec, StoryLocation, WD_FIELD_ADDIN, WordFieldInfo, WordPortError,
    wrap_field_instruction,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER, CLSIDFromProgID, COINIT_APARTMENTTHREADED, CoCreateInstance,
    CoInitializeEx, CoUninitialize, DISPATCH_METHOD, DISPATCH_PROPERTYGET, DISPATCH_PROPERTYPUT,
    DISPPARAMS, IDispatch,
};
use windows::Win32::System::Ole::{DISPID_PROPERTYPUT, GetActiveObject};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::System::Variant::{
    VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_BOOL, VT_I4,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::{BSTR, GUID, IUnknown, Interface, PCWSTR};

type Job = Box<dyn FnOnce(&mut ComSession) + Send>;

enum BridgeMessage {
    Run(Job),
    Stop,
}

struct ComApartmentGuard;

impl Drop for ComApartmentGuard {
    fn drop(&mut self) {
        // SAFETY: dipanggil tepat sekali pada thread STA yang sama setelah `CoInitializeEx` berhasil.
        unsafe {
            CoUninitialize();
        }
    }
}

pub(crate) struct StaBridgeHandle {
    tx: Sender<BridgeMessage>,
    join: Option<JoinHandle<()>>,
    /// Batas waktu satu job COM (audit `A-P2-09`): Word yang tidak merespons tidak boleh
    /// memblokir thread UI tanpa batas.
    timeout: std::time::Duration,
}

/// Batas waktu bawaan untuk satu operasi COM terhadap Word.
pub(crate) const DEFAULT_JOB_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

fn v_bool(b: bool) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                vt: VT_BOOL,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: VARIANT_0_0_0 {
                    boolVal: windows::Win32::Foundation::VARIANT_BOOL(if b { -1 } else { 0 }),
                },
            }),
        },
    }
}

fn v_i32(n: i32) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                vt: VT_I4,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: VARIANT_0_0_0 { lVal: n },
            }),
        },
    }
}

fn wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn win_err_to_port(e: &windows::core::Error, what: &str) -> WordPortError {
    let code = e.code().0 as u32;
    let msg = e.message();
    if crate::is_retryable_busy_hresult_code(code) {
        return WordPortError::BusyOrRejected(format!(
            "{what}: Word sedang sibuk/dialog modal ({code:#x}). Coba kembali setelah dialog ditutup."
        ));
    }
    if code == 0x8007_0005 || code == 0x8004_01E3 {
        return WordPortError::NotRunning(format!(
            "{what}: akses COM ke Word tidak diizinkan ({code:#x}). Bila Word dijalankan sebagai Administrator (Run as Admin), \
             jalankan SitasiRS juga sebagai Administrator agar level UIPI sama."
        ));
    }
    WordPortError::ComError(format!(
        "{what} (HRESULT {:#010x}): {msg}",
        e.code().0 as u32
    ))
}

fn find_dispid(obj: &IDispatch, name: &str) -> Result<i32, WordPortError> {
    let w = wide_null(name);
    let pcw = PCWSTR(w.as_ptr());
    let mut dispid: i32 = 0;
    let iid_null = GUID::from_u128(0);
    // SAFETY: `obj` valid COM `IDispatch`, pointer PCWSTR hidup selama pemanggilan, `dispid` pointer valid tertulis.
    unsafe { obj.GetIDsOfNames(&iid_null, &pcw as *const PCWSTR, 1, 0x0409, &mut dispid) }
        .map_err(|e| win_err_to_port(&e, &format!("GetIDsOfNames({name})")))?;
    Ok(dispid)
}

/// Pemanggilan `IDispatch::Invoke` late-binding (`args` dalam urutan normal; dibalik di `rgvarg`).
fn invoke_raw(
    obj: &IDispatch,
    name: &str,
    flags: windows::Win32::System::Com::DISPATCH_FLAGS,
    args: &[VARIANT],
) -> Result<VARIANT, WordPortError> {
    let dispid = find_dispid(obj, name)?;
    let mut rev: Vec<VARIANT> = args.iter().rev().cloned().collect();
    let named_put = DISPID_PROPERTYPUT;
    let mut named_args = vec![named_put];
    let (named_ptr, c_named) = if flags == DISPATCH_PROPERTYPUT {
        (named_args.as_mut_ptr(), 1_u32)
    } else {
        (std::ptr::null_mut(), 0_u32)
    };
    let dp = DISPPARAMS {
        rgvarg: if rev.is_empty() {
            std::ptr::null_mut()
        } else {
            rev.as_mut_ptr()
        },
        rgdispidNamedArgs: named_ptr,
        cArgs: rev.len() as u32,
        cNamedArgs: c_named,
    };
    let mut result = VARIANT::default();
    let iid_null = GUID::from_u128(0);
    // SAFETY: `obj` adalah `IDispatch` sah pada apartment STA ini, `dp` & `rev` hidup sepanjang Invoke, `result` terinisialisasi default.
    unsafe {
        obj.Invoke(
            dispid,
            &iid_null,
            0x0409,
            flags,
            &dp as *const DISPPARAMS,
            Some(&mut result as *mut VARIANT),
            None,
            None,
        )
    }
    .map_err(|e| win_err_to_port(&e, name))?;
    Ok(result)
}

fn get_prop(obj: &IDispatch, name: &str) -> Result<VARIANT, WordPortError> {
    invoke_raw(obj, name, DISPATCH_PROPERTYGET, &[])
}

fn get_prop1(obj: &IDispatch, name: &str, idx: i32) -> Result<VARIANT, WordPortError> {
    invoke_raw(obj, name, DISPATCH_PROPERTYGET, &[v_i32(idx)])
}

fn call_method(obj: &IDispatch, name: &str, args: &[VARIANT]) -> Result<VARIANT, WordPortError> {
    invoke_raw(obj, name, DISPATCH_METHOD, args)
}

fn put_prop(obj: &IDispatch, name: &str, val: VARIANT) -> Result<(), WordPortError> {
    invoke_raw(obj, name, DISPATCH_PROPERTYPUT, &[val]).map(|_| ())
}

fn as_dispatch(v: &VARIANT) -> Result<IDispatch, WordPortError> {
    IDispatch::try_from(v).map_err(|e| win_err_to_port(&e, "Mengonversi VARIANT ke IDispatch"))
}

fn as_str(v: &VARIANT) -> String {
    BSTR::try_from(v)
        .map(|b| b.display().to_string())
        .unwrap_or_default()
}

fn as_i32(v: &VARIANT) -> i32 {
    i32::try_from(v).unwrap_or_default()
}

/// Mendapatkan `WINWORD.EXE` sedang di foreground (tanpa perlu COM sama sekali — aman dipanggil kapan saja).
pub(crate) fn winword_is_foreground() -> bool {
    // SAFETY: `GetForegroundWindow` selalu aman dipanggil dari thread mana pun (mengembalikan HWND atau NULL).
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return false;
    }
    let mut pid: u32 = 0;
    // SAFETY: `hwnd` non-null dari sistem, `&mut pid` valid untuk ditulis.
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32));
    }
    if pid == 0 {
        return false;
    }
    // SAFETY: membuka handle proses hanya-baca (`PROCESS_QUERY_LIMITED_INFORMATION`) dengan penutupan RAII manual `CloseHandle` di akhir.
    let Ok(h) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return false;
    };
    let name = read_process_image_name(h);
    // SAFETY: handle `h` baru saja didapat dari `OpenProcess` di scope ini dan belum pernah ditutup.
    unsafe {
        let _ = CloseHandle(h);
    }
    name.as_deref()
        .is_some_and(crate::is_winword_executable_name)
}

fn read_process_image_name(h: HANDLE) -> Option<String> {
    let mut buf = vec![0_u16; 1024];
    let mut size: u32 = buf.len() as u32;
    // SAFETY: `buf` teralokasi dengan kapasitas `size` u16 dan ditulis melalui PWSTR.
    unsafe {
        QueryFullProcessImageNameW(
            h,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .ok()?;
    }
    let slice = buf.get(..(size as usize).min(buf.len()))?;
    Some(String::from_utf16_lossy(slice))
}

impl StaBridgeHandle {
    pub fn spawn() -> Self {
        Self::spawn_with_timeout(DEFAULT_JOB_TIMEOUT)
    }

    /// Varian dengan batas waktu eksplisit (dipakai uji dan pemanggil yang butuh tenggat lain).
    pub fn spawn_with_timeout(timeout: std::time::Duration) -> Self {
        let (tx, rx) = mpsc::channel::<BridgeMessage>();
        let join = thread::Builder::new()
            .name("sitasirs-word-com-sta".to_string())
            .spawn(move || {
                // SAFETY: memulai apartment STA baru khusus thread ini; CoUninitialize dipasangkan lewat guard Drop di akhir closure.
                let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                let _keep_com = if hr.is_ok() {
                    Some(ComApartmentGuard)
                } else {
                    None
                };
                let mut session = ComSession::new();
                while let Ok(msg) = rx.recv() {
                    match msg {
                        BridgeMessage::Run(job) => job(&mut session),
                        BridgeMessage::Stop => break,
                    }
                }
            })
            .ok();
        Self {
            tx,
            join,
            timeout,
        }
    }

    pub fn is_winword_foreground_now(&self) -> bool {
        winword_is_foreground()
    }

    /// Menjalankan operasi **baca** dengan retry terbatas (aman diulang: tidak mengubah dokumen).
    pub fn run_sync<R, F>(&self, f: F) -> Result<R, WordPortError>
    where
        R: Send + 'static,
        F: FnMut(&mut ComSession) -> Result<R, WordPortError> + Send + 'static,
    {
        self.run_sync_with(crate::RetryPolicy::default(), f)
    }

    /// Menjalankan operasi **mutasi** dokumen tanpa pengulangan otomatis (audit A-P0-06).
    ///
    /// Word dapat menolak panggilan COM (`RPC_E_CALL_REJECTED`) setelah sebagian pekerjaan berjalan;
    /// mengulang seluruh job akan menyisipkan sitasi/field ganda. Karena itu mutasi bersifat
    /// *at-most-once*: kegagalan dilaporkan ke UI, lalu UI membaca ulang keadaan dokumen.
    pub fn run_sync_once<R, F>(&self, f: F) -> Result<R, WordPortError>
    where
        R: Send + 'static,
        F: FnMut(&mut ComSession) -> Result<R, WordPortError> + Send + 'static,
    {
        self.run_sync_with(crate::RetryPolicy::once(), f)
    }

    fn run_sync_with<R, F>(&self, policy: crate::RetryPolicy, mut f: F) -> Result<R, WordPortError>
    where
        R: Send + 'static,
        F: FnMut(&mut ComSession) -> Result<R, WordPortError> + Send + 'static,
    {
        let (otx, orx) = mpsc::sync_channel::<Result<R, WordPortError>>(1);
        let job: Job = Box::new(move |s| {
            let res = crate::run_with_retry(policy, || f(s));
            let _ = otx.send(res);
        });
        self.tx
            .send(BridgeMessage::Run(job))
            .map_err(|_| WordPortError::ComError("Worker COM STA sudah berhenti.".to_string()))?;
        // Word dapat berhenti merespons (dialog modal, dokumen rusak, atau proses menggantung).
        // Tanpa batas waktu, thread UI ikut membeku selamanya (audit A-P2-09).
        match orx.recv_timeout(self.timeout) {
            Ok(res) => res,
            Err(mpsc::RecvTimeoutError::Timeout) => Err(WordPortError::ComError(format!(
                "Word tidak merespons dalam {} detik; operasi dibatalkan. Simpan dokumen lalu coba lagi.",
                self.timeout.as_secs()
            ))),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(WordPortError::ComError(
                "Tidak ada respons dari worker COM STA.".to_string(),
            )),
        }
    }
}

impl Drop for StaBridgeHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(BridgeMessage::Stop);
        if let Some(h) = self.join.take() {
            let _ = h.join();
        }
    }
}

/// Sesi COM yang hanya pernah disentuh oleh satu STA worker thread.
pub(crate) struct ComSession {
    app: Option<IDispatch>,
    undo_depth: usize,
}

impl ComSession {
    fn new() -> Self {
        Self {
            app: None,
            undo_depth: 0,
        }
    }

    fn word_app(&mut self) -> Result<IDispatch, WordPortError> {
        if let Some(cached) = self.app.clone() {
            if get_prop(&cached, "ActiveDocument").is_ok() || get_prop(&cached, "Version").is_ok() {
                return Ok(cached);
            }
            self.app = None;
        }

        let progid = wide_null("Word.Application");
        // SAFETY: string wide null-terminated valid; CLSID output pointer valid.
        let clsid = unsafe { CLSIDFromProgID(PCWSTR(progid.as_ptr())) }.map_err(|e| {
            WordPortError::NotRunning(format!(
                "Microsoft Word tidak terdeteksi terinstal di komputer ini (CLSIDFromProgID Word.Application gagal: {e})"
            ))
        })?;

        let mut punk: Option<IUnknown> = None;
        // SAFETY: `clsid` pointer valid & immutable, `&mut punk` pointer valid (None awal).
        let active_res =
            unsafe { GetActiveObject(&clsid, None, &mut punk as *mut Option<IUnknown>) };
        let dispatch = match active_res {
            Ok(()) => {
                if let Some(p) = punk {
                    match p.cast::<IDispatch>() {
                        Ok(d) => d,
                        Err(_) => {
                            return Err(WordPortError::ComError(
                                "Objek ActiveObject Word bukan IDispatch".to_string(),
                            ));
                        }
                    }
                } else {
                    return Err(WordPortError::ComError(
                        "GetActiveObject mengembalikan NULL".to_string(),
                    ));
                }
            }
            Err(e) => {
                // Fallback: coba CoCreateInstance CLSCTX_LOCAL_SERVER bila Word belum Running Object Table (namun executable terinstall).
                let created: Result<IDispatch, windows::core::Error> =
                    // SAFETY: `&clsid` valid, outer None, CLSCTX_LOCAL_SERVER valid; pointer result dikelola windows-rs.
                    unsafe { CoCreateInstance(&clsid, None::<&IUnknown>, CLSCTX_LOCAL_SERVER) };
                match created {
                    Ok(d) => {
                        let _ = put_prop(&d, "Visible", VARIANT::from(true));
                        d
                    }
                    Err(ce) => {
                        return Err(WordPortError::NotRunning(format!(
                            "Microsoft Word sedang tidak berjalan atau belum dapat dihubungi (GetActiveObject: {}; fallback CoCreateInstance: {}). \
                             Buka Microsoft Word terlebih dahulu. Bila Word dijalankan sebagai Administrator, jalankan SitasiRS sebagai Administrator juga (UIPI).",
                            e.code().0 as u32,
                            ce.code().0 as u32
                        )));
                    }
                }
            }
        };

        self.app = Some(dispatch.clone());
        Ok(dispatch)
    }

    fn active_doc(&mut self) -> Result<IDispatch, WordPortError> {
        let app = self.word_app()?;
        let v = get_prop(&app, "ActiveDocument").map_err(|e| match e {
            WordPortError::ComError(_) => WordPortError::NotRunning(
                "Tidak ada dokumen (.docx) yang sedang aktif dibuka di Microsoft Word.".to_string(),
            ),
            other => other,
        })?;
        as_dispatch(&v)
    }

    pub fn document_name(&self) -> String {
        if let Some(a) = self.app.as_ref() {
            if let Ok(dv) = get_prop(a, "ActiveDocument") {
                if let Ok(doc) = as_dispatch(&dv) {
                    if let Ok(nv) = get_prop(&doc, "Name") {
                        let s = as_str(&nv);
                        if !s.trim().is_empty() {
                            return s;
                        }
                    }
                }
            }
        }
        "Dokumen Word".to_string()
    }

    pub fn start_undo_record(&mut self, name: &str) -> Result<(), WordPortError> {
        let app = self.word_app()?;
        let ur_v = get_prop(&app, "UndoRecord").map_err(|_| {
            WordPortError::ComError("Application.UndoRecord tidak tersedia".to_string())
        })?;
        let ur = as_dispatch(&ur_v)?;
        call_method(&ur, "StartCustomRecord", &[VARIANT::from(name)])
            .map_err(|e| ctx_err(e, "StartCustomRecord"))?;
        self.undo_depth += 1;
        Ok(())
    }

    pub fn end_undo_record(&mut self) -> Result<(), WordPortError> {
        if self.undo_depth == 0 {
            return Ok(());
        }
        let app = self.word_app()?;
        if let Ok(ur_v) = get_prop(&app, "UndoRecord") {
            if let Ok(ur) = as_dispatch(&ur_v) {
                call_method(&ur, "EndCustomRecord", &[])
                    .map_err(|e| ctx_err(e, "EndCustomRecord"))?;
            }
        }
        self.undo_depth -= 1;
        Ok(())
    }

    pub fn insert_text_at_selection(&mut self, text: &str) -> Result<(), WordPortError> {
        let app = self.word_app()?;
        let sel_v = get_prop(&app, "Selection")?;
        let sel = as_dispatch(&sel_v)?;
        call_method(&sel, "TypeText", &[VARIANT::from(text)])
            .map(|_| ())
            .map_err(|e| ctx_err(e, "Selection.TypeText"))
    }

    pub fn insert_field(&mut self, spec: &FieldInsertionSpec) -> Result<(), WordPortError> {
        let app = self.word_app()?;
        let doc = self.active_doc()?;
        let sel_v = get_prop(&app, "Selection")?;
        let sel = as_dispatch(&sel_v)?;
        let rng_v = get_prop(&sel, "Range")?;
        let rng = as_dispatch(&rng_v)?;

        let fields_v = get_prop(&doc, "Fields")?;
        let fields = as_dispatch(&fields_v)?;
        let instr = wrap_field_instruction(&spec.code);
        // wdFieldAddin = 81; PreserveFormatting = true (`msoTrue`/`true`).
        let added_v = call_method(
            &fields,
            "Add",
            &[
                VARIANT::from(rng.clone()),
                v_i32(WD_FIELD_ADDIN),
                VARIANT::from(instr.as_str()),
                v_bool(true),
            ],
        )
        .map_err(|e| ctx_err(e, "Fields.Add(wdFieldAddin=81)"))?;

        let field = if let Ok(f) = IDispatch::try_from(&added_v) {
            f
        } else {
            // Beberapa driver Word mengembalikan Range dari Fields.Add alih-alih Field; ambil Field pertama di range itu.
            let ret_range = as_dispatch(&added_v)?;
            let rf_v = get_prop(&ret_range, "Fields")?;
            let rf = as_dispatch(&rf_v)?;
            let f1 = get_prop1(&rf, "Item", 1)?;
            as_dispatch(&f1)?
        };

        let para_fmt = spec
            .paragraph_format
            .unwrap_or(ParagraphFormatSpec::plain());
        write_field_result(&field, std::slice::from_ref(&spec.display_spans), &para_fmt)?;
        Ok(())
    }

    pub fn list_fields(&mut self) -> Result<Vec<WordFieldInfo>, WordPortError> {
        let doc = self.active_doc()?;
        let all = self.collect_story_fields_from_doc(&doc)?;
        let mut out: Vec<WordFieldInfo> = Vec::with_capacity(all.len());
        for (fld, story) in all {
            let ft = get_prop(&fld, "Type")
                .ok()
                .map(|v| as_i32(&v))
                .unwrap_or(WD_FIELD_ADDIN);
            let code = field_code_text(&fld);
            let result_text = get_prop(&fld, "Result")
                .ok()
                .and_then(|rv| as_dispatch(&rv).ok())
                .map(|r| as_str(&get_prop(&r, "Text").unwrap_or_default()))
                .unwrap_or_default();
            let locked = get_prop(&fld, "Locked")
                .ok()
                .map(|lv| as_i32(&lv) != 0)
                .unwrap_or(false);
            out.push(WordFieldInfo {
                index: out.len() + 1,
                field_type: ft,
                code: wrap_field_instruction(&code),
                result_text,
                is_locked: locked,
                story,
            });
        }
        Ok(out)
    }

    fn collect_story_fields_from_doc(
        &self,
        doc: &IDispatch,
    ) -> Result<Vec<(IDispatch, StoryLocation)>, WordPortError> {
        let mut result: Vec<(IDispatch, StoryLocation)> = Vec::new();
        let sr_root_v = get_prop(doc, "StoryRanges")?;
        let sr_root = as_dispatch(&sr_root_v)?;

        // WdStoryType: 1 = wdMainTextStory, 2 = wdFootnotesStory, 3 = wdEndnotesStory.
        let story_specs = [
            (1_i32, StoryLocation::MainText),
            (2, StoryLocation::Footnotes),
            (3, StoryLocation::Endnotes),
        ];
        for (sid, sloc) in story_specs {
            let first_sr = match get_prop1(&sr_root, "Item", sid)
                .ok()
                .and_then(|v| IDispatch::try_from(&v).ok())
            {
                Some(s) => s,
                None => continue,
            };
            // `NextStoryRange` menghubungkan beberapa story (mis. beberapa bagian footnote) bila ada.
            let mut cur = first_sr.clone();
            let mut chain: Vec<IDispatch> = vec![first_sr];
            for _ in 0..16 {
                let next = get_prop(&cur, "NextStoryRange")
                    .ok()
                    .and_then(|nv| IDispatch::try_from(&nv).ok())
                    .filter(|d| d != &cur);
                match next {
                    Some(n) => {
                        chain.push(n.clone());
                        cur = n;
                    }
                    None => break,
                }
            }

            for sr in chain {
                if let Ok(flds_v) = get_prop(&sr, "Fields") {
                    if let Ok(flds) = IDispatch::try_from(&flds_v) {
                        let count = get_prop(&flds, "Count")
                            .ok()
                            .map(|c| as_i32(&c))
                            .unwrap_or(0);
                        for i in 1..=count {
                            if let Ok(fv) = get_prop1(&flds, "Item", i) {
                                if let Ok(f) = IDispatch::try_from(&fv) {
                                    result.push((f, sloc));
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(result)
    }

    fn nth_field(&self, doc: &IDispatch, index: usize) -> Result<IDispatch, WordPortError> {
        if index == 0 {
            return Err(WordPortError::ComError(
                "Indeks field 1-based, bukan 0".to_string(),
            ));
        }
        let all = self.collect_story_fields_from_doc(doc)?;
        all.into_iter()
            .nth(index - 1)
            .map(|(f, _)| f)
            .ok_or_else(|| WordPortError::ComError(format!("Field indeks {index} tidak ditemukan")))
    }

    pub fn update_field(
        &mut self,
        index: usize,
        new_code: &str,
        new_spans: &[RichSpan],
    ) -> Result<(), WordPortError> {
        let doc = self.active_doc()?;
        let f = self.nth_field(&doc, index)?;
        let locked = get_prop(&f, "Locked")
            .ok()
            .map(|v| as_i32(&v) != 0)
            .unwrap_or(false);
        if locked {
            return Err(WordPortError::ComError(format!("Field #{index} terkunci.")));
        }
        let code_range = get_prop(&f, "Code")?;
        let cr = as_dispatch(&code_range)?;
        put_prop(
            &cr,
            "Text",
            VARIANT::from(wrap_field_instruction(new_code).as_str()),
        )
        .map_err(|e| ctx_err(e, "Menulis Field.Code"))?;

        let cur_spans: Vec<Vec<RichSpan>> = vec![new_spans.to_vec()];
        write_field_result(&f, &cur_spans, &ParagraphFormatSpec::plain())?;
        Ok(())
    }

    pub fn unlink_field(&mut self, index: usize) -> Result<(), WordPortError> {
        let doc = self.active_doc()?;
        let f = self.nth_field(&doc, index)?;
        call_method(&f, "Unlink", &[])
            .map(|_| ())
            .map_err(|e| ctx_err(e, "Field.Unlink"))
    }

    pub fn set_bibliography_paragraphs(
        &mut self,
        code: &str,
        paragraphs: &[Vec<RichSpan>],
        paragraph_format: &ParagraphFormatSpec,
    ) -> Result<(), WordPortError> {
        let doc = self.active_doc()?;
        let existing_all = self.collect_story_fields_from_doc(&doc)?;
        let mut found: Option<IDispatch> = None;
        for (f, _) in &existing_all {
            let c = field_code_text(f);
            if sitasirs_word_protocol::is_bibliography_code(&c) {
                found = Some(f.clone());
                break;
            }
        }

        let field = match found {
            Some(f) => f,
            None => {
                let content_v = get_prop(&doc, "Content")?;
                let content = as_dispatch(&content_v)?;
                let start_v = get_prop(&content, "End")?;
                let end_pos = as_i32(&start_v);
                // Range di akhir dokumen (`Range(Start, End)`) — `Document.Range` atau `Content`.
                let fields_v = get_prop(&doc, "Fields")?;
                let fields = as_dispatch(&fields_v)?;
                let rng_method_args = {
                    let doc_dup: Result<IDispatch, _> =
                        get_prop(&content, "Duplicate").and_then(|v| as_dispatch(&v));
                    match doc_dup {
                        Ok(dup) => {
                            put_prop(&dup, "Start", v_i32(end_pos.saturating_sub(1).max(0)))?;
                            put_prop(&dup, "End", v_i32(end_pos))?;
                            dup
                        }
                        Err(_) => content.clone(),
                    }
                };
                let add_res = call_method(
                    &fields,
                    "Add",
                    &[
                        VARIANT::from(rng_method_args.clone()),
                        v_i32(WD_FIELD_ADDIN),
                        VARIANT::from(wrap_field_instruction(code).as_str()),
                        v_bool(true),
                    ],
                )
                .map_err(|e| ctx_err(e, "Menambahkan field ADDIN CSL_BIBLIOGRAPHY"))?;

                IDispatch::try_from(&add_res)
                    .ok()
                    .or_else(|| {
                        let f_all = self.collect_story_fields_from_doc(&doc).ok()?;
                        f_all.into_iter().rev().map(|(f, _)| f).find(|f| {
                            sitasirs_word_protocol::is_bibliography_code(&field_code_text(f))
                        })
                    })
                    .ok_or_else(|| {
                        WordPortError::ComError(
                            "Field daftar pustaka tidak berhasil dibuat".to_string(),
                        )
                    })?
            }
        };

        // Pastikan kode field-nya memakai format SitasiRS terbaru bila dulunya Zotero/lain? Hanya isi kode SitasiRS bila memang SitasiRS.
        write_field_result(&field, paragraphs, paragraph_format)
    }

    pub fn bibliography_texts(&mut self) -> Result<Vec<String>, WordPortError> {
        let doc = self.active_doc()?;
        let all = self.collect_story_fields_from_doc(&doc)?;
        let mut out = Vec::new();
        for (f, _) in all {
            if sitasirs_word_protocol::is_bibliography_code(&field_code_text(&f)) {
                if let Ok(rv) = get_prop(&f, "Result") {
                    if let Ok(r) = as_dispatch(&rv) {
                        let t = get_prop(&r, "Text").map(|v| as_str(&v)).unwrap_or_default();
                        out.extend(
                            t.split(['\r', '\n'])
                                .filter(|s| !s.trim().is_empty())
                                .map(str::to_string),
                        );
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn unlink_all_addin_fields(&mut self) -> Result<usize, WordPortError> {
        let doc = self.active_doc()?;
        let all = self.collect_story_fields_from_doc(&doc)?;
        let mut count = 0_usize;
        for (f, _) in all.into_iter().rev() {
            let code = field_code_text(&f);
            let u = code.trim_start().to_ascii_uppercase();
            let is_addin = u.starts_with("ADDIN")
                || get_prop(&f, "Type")
                    .ok()
                    .map(|v| as_i32(&v) == WD_FIELD_ADDIN)
                    .unwrap_or(false);
            if is_addin {
                call_method(&f, "Unlink", &[]).map_err(|e| ctx_err(e, "Field.Unlink"))?;
                count += 1;
            }
        }
        Ok(count)
    }

    pub fn save_snapshot_docx(&mut self, dest_path: &Path) -> Result<(), WordPortError> {
        let doc = self.active_doc()?;
        let path_str = dest_path.to_string_lossy().replace('/', "\\");
        // SaveCopyAs menyimpan salinan tanpa mengubah nama/path dokumen aktif user.
        call_method(&doc, "SaveCopyAs", &[VARIANT::from(path_str.as_str())])
            .map_err(|e| ctx_err(e, "Document.SaveCopyAs"))
            .map(|_| ())
    }

    /// *Export Clean Copy* (`MASTER_PROMPT.md` §5.6.5):
    /// Membaca file `.docx` asli di disk (`ActiveDocument.FullName`) lalu menulis `<stem>_clean.docx` baru lewat
    /// pembuka paket ZIP/OOXML murni (`sitasirs_word_protocol::export_clean_docx_file`) yang menghapus run instruksi
    /// `fldChar`/`instrText` sambil mempertahankan seluruh run hasil (lengkap dengan `<w:i/>` dan `<w:pPr><w:ind .../>`).
    /// File asli di disk maupun dokumen yang sedang terbuka di Word tidak diubah sama sekali!
    pub fn export_clean_docx_to(&mut self, dest_path: &Path) -> Result<usize, WordPortError> {
        let doc = self.active_doc()?;
        let full_name_v = get_prop(&doc, "FullName")
            .map_err(|_| WordPortError::ComError("Dokumen Word belum disimpan ke disk (FullName kosong). Simpan dokumen dengan Ctrl+S terlebih dahulu.".to_string()))?;
        let src_str = as_str(&full_name_v);
        let src_path = PathBuf::from(src_str);
        if !src_path.is_file() {
            return Err(WordPortError::ComError(format!(
                "Berkas sumber dokumen ({}) belum ada di disk — simpan dokumen dulu dengan Ctrl+S, lalu ulangi Export Clean Copy.",
                src_path.display()
            )));
        }
        sitasirs_word_protocol::export_clean_docx_file(&src_path, dest_path)
    }
}

fn field_code_text(f: &IDispatch) -> String {
    get_prop(f, "Code")
        .ok()
        .and_then(|cv| as_dispatch(&cv).ok())
        .map(|c| get_prop(&c, "Text").map(|t| as_str(&t)).unwrap_or_default())
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn write_field_result(
    field: &IDispatch,
    paras_spans: &[Vec<RichSpan>],
    para_fmt: &ParagraphFormatSpec,
) -> Result<(), WordPortError> {
    let res_v = get_prop(field, "Result")?;
    let res_rng = as_dispatch(&res_v)?;
    let full_text: String = paras_spans
        .iter()
        .map(|p| plain_text(p))
        .collect::<Vec<_>>()
        .join("\r");
    put_prop(&res_rng, "Text", VARIANT::from(full_text.as_str()))
        .map_err(|e| ctx_err(e, "Menulis Field.Result.Text"))?;

    // Ambil ulang `field.Result` setelah `.Text` diganti (objek Range lama kadang invalid setelah mutasi).
    let fresh_res = get_prop(field, "Result")
        .ok()
        .and_then(|rv| as_dispatch(&rv).ok())
        .unwrap_or(res_rng);
    let start_pos = get_prop(&fresh_res, "Start")
        .ok()
        .map(|v| as_i32(&v))
        .unwrap_or(0);

    let mut cur_offset: usize = 0;
    for (pi, para_sp) in paras_spans.iter().enumerate() {
        for sp in para_sp {
            let u16_len = sp.text.encode_utf16().count();
            if u16_len > 0 {
                apply_span_font(&fresh_res, start_pos, cur_offset, u16_len, sp)?;
            }
            cur_offset = cur_offset.saturating_add(u16_len);
        }
        if pi + 1 < paras_spans.len() {
            cur_offset = cur_offset.saturating_add(1); // '\r' 1 karakter paragraf
        }
    }

    // Format paragraf (hanging indent / left indent / spasi setelah) hanya untuk daftar pustaka (multi-paragraf atau indent > 0).
    if para_fmt.left_indent_pt.abs() > 0.01
        || para_fmt.first_line_indent_pt.abs() > 0.01
        || paras_spans.len() > 1
    {
        if let Ok(ps_v) = get_prop(&fresh_res, "Paragraphs") {
            if let Ok(ps) = as_dispatch(&ps_v) {
                let pcount = get_prop(&ps, "Count").ok().map(|v| as_i32(&v)).unwrap_or(0);
                let max_apply = (pcount as usize).min(paras_spans.len().max(1));
                for k in 1..=max_apply {
                    if let Ok(pv) = get_prop1(&ps, "Item", k as i32) {
                        if let Ok(p_obj) = as_dispatch(&pv) {
                            // Di COM Microsoft Word, `Paragraph` memiliki properti `.Format`
                            // (atau `.Range.ParagraphFormat`), bukan `.ParagraphFormat` langsung.
                            let pf_res = get_prop(&p_obj, "Format").or_else(|_| {
                                get_prop(&p_obj, "Range")
                                    .and_then(|rv| as_dispatch(&rv))
                                    .and_then(|rng| get_prop(&rng, "ParagraphFormat"))
                            });
                            if let Ok(pf_v) = pf_res {
                                if let Ok(pf) = as_dispatch(&pf_v) {
                                    let left = VARIANT::from(para_fmt.left_indent_pt);
                                    let first = VARIANT::from(para_fmt.first_line_indent_pt);
                                    let after = VARIANT::from(para_fmt.space_after_pt);
                                    let _ = put_prop(&pf, "LeftIndent", left);
                                    let _ = put_prop(&pf, "FirstLineIndent", first);
                                    let _ = put_prop(&pf, "SpaceAfter", after);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn apply_span_font(
    parent_range: &IDispatch,
    base_start: i32,
    rel_start: usize,
    u16_len: usize,
    sp: &RichSpan,
) -> Result<(), WordPortError> {
    let dup_v = get_prop(parent_range, "Duplicate")?;
    let dup = as_dispatch(&dup_v)?;
    let abs_s = base_start.saturating_add(rel_start.min(i32::MAX as usize) as i32);
    let abs_e = abs_s.saturating_add(u16_len.min(i32::MAX as usize) as i32);
    put_prop(&dup, "Start", v_i32(abs_s))?;
    put_prop(&dup, "End", v_i32(abs_e))?;
    let font_v = get_prop(&dup, "Font")?;
    let font = as_dispatch(&font_v)?;
    put_prop(&font, "Italic", v_i32(if sp.italic { -1 } else { 0 }))?;
    put_prop(&font, "Bold", v_i32(if sp.bold { -1 } else { 0 }))?;
    put_prop(&font, "Underline", v_i32(i32::from(sp.underline)))?;
    let _ = put_prop(
        &font,
        "Superscript",
        v_i32(if sp.superscript { -1 } else { 0 }),
    );
    let _ = put_prop(&font, "Subscript", v_i32(if sp.subscript { -1 } else { 0 }));
    Ok(())
}

fn ctx_err(e: WordPortError, action: &str) -> WordPortError {
    match e {
        WordPortError::BusyOrRejected(m) => WordPortError::BusyOrRejected(format!("{action}: {m}")),
        WordPortError::NotRunning(m) => WordPortError::NotRunning(format!("{action}: {m}")),
        WordPortError::ComError(m) => WordPortError::ComError(format!("{action}: {m}")),
        other => WordPortError::ComError(format!("{action}: {other}")),
    }
}
