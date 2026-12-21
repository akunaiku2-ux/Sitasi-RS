use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use sitasirs_core_model::{MetadataSource, Reference};
use wiremock::matchers::{method, path_regex, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::{
    LookupClient, LookupCredentials, LookupEndpoints, LookupError, OjsMeta, decode_html_entities,
    extract_ojs_meta, ojs_meta_to_reference, parse_arxiv_atom, parse_openalex_work,
    parse_pubmed_xml,
};

fn test_endpoints(uri: &str) -> LookupEndpoints {
    LookupEndpoints {
        crossref_base: format!("{uri}/crossref"),
        datacite_base: format!("{uri}/datacite"),
        openalex_base: format!("{uri}/openalex"),
        unpaywall_base: format!("{uri}/unpaywall/v2"),
        pubmed_base: format!("{uri}/eutils"),
        arxiv_base: format!("{uri}/arxiv/api/query"),
        semantic_scholar_base: format!("{uri}/s2/graph/v1"),
        openlibrary_base: format!("{uri}/openlibrary/search.json"),
        googlebooks_base: format!("{uri}/gbooks/v1/volumes"),
    }
}

fn crossref_message_json() -> serde_json::Value {
    json!({
        "DOI": "10.1234/jkma.5678",
        "type": "journal-article",
        "title": ["Pencegahan Infeksi Saluran Kemih pada Lansia"],
        "author": [
            {"family": "Rahmawati", "given": "Nur"},
            {"family": "Nasution", "given": "Fajar"}
        ],
        "container-title": ["Jurnal Kesehatan Masyarakat Aceh"],
        "publisher": "Universitas Syiah Kuala",
        "volume": "15",
        "issue": "3",
        "page": "210-219",
        "ISSN": ["0216-1230"],
        "issued": {"date-parts": [[2024, 7, 1]]},
        "URL": "https://doi.org/10.1234/jkma.5678",
        "abstract": "<jats:p>Penelitian ini mengevaluasi <i>pencegahan</i> infeksi &amp; kepatuhan.</jats:p>"
    })
}

#[tokio::test]
async fn crossref_doi_lookup_via_wiremock_and_no_email_leak() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/crossref/works/.*"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/json")
                .set_body_json(json!({ "status": "ok", "message": crossref_message_json() })),
        )
        .expect(1)
        .mount(&server)
        .await;

    // Email kosong -> tidak boleh ada query `mailto` yang terkirim.
    Mock::given(query_param("mailto", "anything@example.com"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;

    let client = LookupClient::with_endpoints(
        LookupCredentials::default(),
        test_endpoints(&server.uri()),
        None,
        None,
        Some(10),
    )
    .expect("build client");
    let r = client
        .lookup_by_doi("https://doi.org/10.1234/JKMA.5678")
        .await
        .expect("lookup crossref");

    assert_eq!(r.doi, "10.1234/jkma.5678");
    assert_eq!(r.title, "Pencegahan Infeksi Saluran Kemih pada Lansia");
    assert_eq!(r.authors.len(), 2);
    assert_eq!(r.authors[0].family_name, "Rahmawati");
    assert_eq!(r.container_title, "Jurnal Kesehatan Masyarakat Aceh");
    assert_eq!(r.pages, "210-219");
    assert_eq!(r.year, Some(2024));
    assert!(r.abstract_text.contains("pencegahan infeksi & kepatuhan"));
    assert!(!r.citekey.is_empty());
    assert!(
        !server
            .received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .any(|req| req.url.query().unwrap_or("").contains("mailto"))
    );
}

#[tokio::test]
async fn crossref_query_email_polite_pool_sent_only_when_filled() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(query_param("mailto", "peneliti@example.com"))
        .and(query_param("query.bibliographic", "kepatuhan cuci tangan"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/json")
                .set_body_json(json!({ "message": { "items": [crossref_message_json()] } })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = LookupClient::with_endpoints(
        LookupCredentials {
            polite_pool_email: "peneliti@example.com".to_string(),
            openalex_api_key: String::new(),
            semantic_scholar_api_key: String::new(),
        },
        test_endpoints(&server.uri()),
        None,
        None,
        Some(10),
    )
    .expect("client");
    let hits = client
        .search_by_title("kepatuhan cuci tangan", 3)
        .await
        .expect("search ok");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].volume, "15");
}

#[tokio::test]
async fn datacite_fallback_when_crossref_returns_404() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/crossref/works/.*"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path_regex("^/datacite/dois/.*"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/json")
                .set_body_json(json!({
                    "data": {
                        "id": "10.5281/zenodo.1234567",
                        "attributes": {
                            "doi": "10.5281/zenodo.1234567",
                            "titles": [{"title": "Dataset Suhu Permukaan Aceh 2023"}],
                            "creators": [
                                {"name": "Badan Riset Aceh", "nameType": "Organizational"},
                                {"givenName": "Dedi", "familyName": "Firmansyah"}
                            ],
                            "publicationYear": 2023,
                            "publisher": "Zenodo",
                            "types": {"resourceTypeGeneral": "Dataset"},
                            "url": "https://zenodo.org/records/1234567"
                        }
                    }
                })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = LookupClient::with_endpoints(
        LookupCredentials::default(),
        test_endpoints(&server.uri()),
        None,
        None,
        Some(10),
    )
    .expect("client");

    let r = client
        .lookup_by_doi("10.5281/zenodo.1234567")
        .await
        .expect("datacite fallback");
    assert_eq!(r.doi, "10.5281/zenodo.1234567");
    assert_eq!(r.item_type, sitasirs_core_model::ItemType::Dataset);
    assert_eq!(r.authors.len(), 2);
    assert!(r.authors[0].is_single_name, "badan korporat harus literal");
    assert_eq!(r.authors[1].family_name, "Firmansyah");
}

#[tokio::test]
async fn retry_on_429_respects_retry_after_zero_header() {
    struct Flaky {
        calls: AtomicUsize,
    }
    impl Respond for Flaky {
        fn respond(&self, _req: &Request) -> ResponseTemplate {
            let n = self.calls.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                ResponseTemplate::new(429)
                    .insert_header("Retry-After", "0")
                    .set_body_string("Too Many Requests")
            } else {
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/json")
                    .set_body_json(json!({ "message": crossref_message_json() }))
            }
        }
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(Flaky {
            calls: AtomicUsize::new(0),
        })
        .expect(2)
        .mount(&server)
        .await;

    let client = LookupClient::with_endpoints(
        LookupCredentials::default(),
        test_endpoints(&server.uri()),
        None,
        None,
        Some(10),
    )
    .expect("client");
    let r = client
        .lookup_by_doi("10.1234/jkma.5678")
        .await
        .expect("setelah retry 429 harus berhasil");
    assert_eq!(r.volume, "15");
}

#[tokio::test]
async fn unpaywall_skipped_without_valid_polite_email() {
    let server = MockServer::start().await;
    let client = LookupClient::with_endpoints(
        LookupCredentials::default(),
        test_endpoints(&server.uri()),
        None,
        None,
        Some(10),
    )
    .expect("client");

    // Email kosong / invalid → Ok(vec![]) tanpa mock dan tanpa request HTTP sama sekali.
    let urls = crate::fetch_unpaywall_pdf_urls(&client, "10.1234/jkma.5678", "")
        .await
        .expect("unpaywall empty ok");
    assert!(urls.is_empty());
    let urls_bad = crate::fetch_unpaywall_pdf_urls(&client, "10.1234/jkma.5678", "bukan-email")
        .await
        .expect("unpaywall invalid email ok");
    assert!(urls_bad.is_empty());
    let reqs_before = server.received_requests().await.unwrap_or_default();
    assert!(
        reqs_before.is_empty(),
        "email kosong/invalid tidak boleh menembak Unpaywall"
    );

    // Email valid terisi → 1 request GET ke `/unpaywall/{doi}?email=...` dan URL PDF terbaca.
    Mock::given(method("GET"))
        .and(path_regex("^/unpaywall/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "best_oa_location": {
                "url_for_pdf": "https://repositori.example.org/unduh/artikel-5678.pdf"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let urls2 =
        crate::fetch_unpaywall_pdf_urls(&client, "10.1234/jkma.5678", "researcher@example.com")
            .await
            .expect("unpaywall call");
    assert_eq!(
        urls2,
        vec!["https://repositori.example.org/unduh/artikel-5678.pdf".to_string()]
    );
    let reqs = server.received_requests().await.unwrap_or_default();
    assert_eq!(
        reqs.len(),
        1,
        "hanya panggilan dengan email valid yang menembak Unpaywall"
    );
    assert!(
        reqs[0]
            .url
            .query()
            .unwrap_or("")
            .contains("email=researcher%40example.com")
    );
}

#[tokio::test]
async fn openalex_parse_and_unpaywall_order_oa_chain_and_pdf_download_verification() {
    let server = MockServer::start().await;
    let uri = server.uri();

    // Unpaywall tidak terisi? Biarkan polite email diisi, Unpaywall mengembalikan URL PDF pertama ke /oa/unpaywall.pdf.
    Mock::given(method("GET"))
        .and(path_regex("^/unpaywall/v2/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "doi": "10.1234/jkma.5678",
            "is_oa": true,
            "best_oa_location": {
                "url_for_pdf": format!("{uri}/oa/unpaywall.pdf"),
                "url": format!("{uri}/landing"),
                "license": "cc-by"
            }
        })))
        .mount(&server)
        .await;

    // Unpaywall memberikan HTML paywall palsu (simulasi situs penyedia yang mengarah ke halaman login).
    Mock::given(method("GET"))
        .and(wiremock::matchers::path("/oa/unpaywall.pdf"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/html")
                .set_body_string("<html><form>Please sign in to download PDF</form></html>"),
        )
        .expect(1)
        .mount(&server)
        .await;

    // OpenAlex best_oa_location.pdf_url -> PDF sah!
    Mock::given(method("GET"))
        .and(path_regex("^/openalex/works/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": format!("{uri}/openalex/W123"),
            "doi": "https://doi.org/10.1234/jkma.5678",
            "title": "Pencegahan Infeksi Saluran Kemih pada Lansia",
            "publication_year": 2024,
            "type": "article",
            "abstract_inverted_index": {
                "Tujuan": [0],
                "penelitian": [1],
                "ini": [2],
                "mencegah": [3],
                "infeksi.": [4]
            },
            "best_oa_location": {
                "pdf_url": format!("{uri}/oa/openalex-legal.pdf")
            }
        })))
        .mount(&server)
        .await;

    let pdf_bytes = b"%PDF-1.4\n1 0 obj <<>> endobj\ntrailer <<>>\n%%EOF\n".to_vec();
    Mock::given(method("GET"))
        .and(wiremock::matchers::path("/oa/openalex-legal.pdf"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/pdf")
                .set_body_bytes(pdf_bytes.clone()),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = LookupClient::with_endpoints(
        LookupCredentials::default(),
        test_endpoints(&uri),
        None,
        None,
        Some(10),
    )
    .expect("client");

    let r = Reference {
        doi: "10.1234/jkma.5678".to_string(),
        title: "Pencegahan Infeksi Saluran Kemih pada Lansia".to_string(),
        metadata_source: MetadataSource::Crossref,
        ..Reference::default()
    };

    let tmp_dir = std::env::temp_dir().join(format!(
        "sitasirs-oa-test-{}",
        sitasirs_core_model::generate_short_id()
    ));
    std::fs::create_dir_all(&tmp_dir).expect("buat temp dir");
    let dest = tmp_dir.join("hasil_oa.pdf");

    let (saved, source) =
        crate::download_open_access_pdf(&client, &r, &dest, "peneliti@kampus.test", 100, None)
            .await
            .expect("OpenAlex OA fallback harus berhasil ketika Unpaywall URL mengirim HTML login");

    assert!(dest.is_file());
    assert_eq!(std::fs::read(&saved).unwrap_or_default(), pdf_bytes);
    assert!(source.contains("OpenAlex"));

    // Uji parser abstrak inverted-index OpenAlex secara langsung juga.
    let oa_val = json!({
        "title": "Judul Uji",
        "abstract_inverted_index": {"kedua": [1], "pertama": [0], "ketiga": [2]}
    });
    let oar = parse_openalex_work(&oa_val).expect("openalex parse");
    assert_eq!(oar.abstract_text, "pertama kedua ketiga");

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn ojs_meta_extractor_tolerates_attribute_order_and_strips_degrees_only_on_authors() {
    let html = r#"<!DOCTYPE html>
<html><head>
<meta content='Penelitian Dr. Sutanto &amp; Efikasi Vaksin pada Anak' name='citation_title'>
<meta content="dr. H. Rina Kartika, M.Kes., Sp.A." name="citation_author" />
<meta name='citation_author' content='Prof. Dr. Budi Santoso, S.Kp., M.Nurs.'>
<meta content="10.1234/jkk.2024.88" property="citation_doi" name="citation_doi">
<meta name="citation_journal_title" content="Jurnal Keperawatan Nusantara">
<meta name="citation_volume" content="19">
<meta name="citation_issue" content="1">
<meta name="citation_firstpage" content="33">
<meta name="citation_lastpage" content="41">
<meta name="citation_issn" content="0215-3935">
<meta name="citation_publication_date" content="2024/05/10">
<meta content='/index.php/jkn/article/download/812/391' name='citation_pdf_url'>
<meta name="citation_abstract" content="Latar belakang: infeksi &amp; resistansi.">
</head><body>...</body></html>"#;

    let m: OjsMeta = extract_ojs_meta(html, "https://jurnal.unsyiah.ac.id/jkn/article/view/812");
    assert_eq!(m.title, "Penelitian Dr. Sutanto & Efikasi Vaksin pada Anak");
    assert_eq!(m.authors.len(), 2);
    assert_eq!(m.doi, "10.1234/jkk.2024.88");
    assert_eq!(m.pages, "33-41");
    assert_eq!(m.issn, "0215-3935");
    assert_eq!(
        m.pdf_url,
        "https://jurnal.unsyiah.ac.id/index.php/jkn/article/download/812/391"
    );

    let r = ojs_meta_to_reference(&m, "https://jurnal.unsyiah.ac.id/jkn/article/view/812");
    assert!(
        r.title.contains("Dr. Sutanto"),
        "gelar pada JUDUL artikel TIDAK boleh dihapus: {}",
        r.title
    );
    assert_eq!(r.authors.len(), 2);
    assert!(
        !r.authors[0]
            .family_name
            .to_ascii_lowercase()
            .contains("m.kes")
            && !r.authors[0].given_name.to_ascii_lowercase().contains("dr."),
        "gelar akademik pada penulis dibersihkan: {:?}",
        r.authors[0]
    );
    assert_eq!(r.year, Some(2024));
    assert_eq!(r.month, Some(5));
    assert_eq!(r.day, Some(10));
    assert_eq!(r.metadata_source, MetadataSource::OjsHtml);

    assert_eq!(
        decode_html_entities("A &amp; B &#8211; C &#x2013; D"),
        "A & B – C – D"
    );
}

#[test]
fn pubmed_xml_and_arxiv_atom_parsing() {
    let pubmed_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<PubmedArticleSet>
  <PubmedArticle>
    <MedlineCitation>
      <PMID>31415926</PMID>
      <Article>
        <Journal>
          <ISSN IssnType="Print">0378-1119</ISSN>
          <Title>Journal of Biomedical Research</Title>
          <JournalIssue>
            <Volume>18</Volume>
            <Issue>4</Issue>
            <PubDate><Year>2022</Year><Month>Jan</Month><Day>15</Day></PubDate>
          </JournalIssue>
        </Journal>
        <ArticleTitle>Mechanisms of Antibiotic Resistance in <i>Escherichia coli</i> &amp; Clinical Outcomes</ArticleTitle>
        <Abstract>
          <AbstractText Label="BACKGROUND">Latar belakang resistansi obat meningkat.</AbstractText>
          <AbstractText Label="METHODS">Kami menelaah 240 isolat.</AbstractText>
        </Abstract>
        <AuthorList>
          <Author><LastName>Iskandar</LastName><ForeName>Muhammad Amin</ForeName><Initials>MA</Initials></Author>
          <Author><LastName>Siregar</LastName><Initials>Y</Initials></Author>
          <Author><CollectiveName>The Indonesian Microbiology Consortium</CollectiveName></Author>
        </AuthorList>
        <Pagination><MedlinePgn>105-8</MedlinePgn></Pagination>
      </Article>
    </MedlineCitation>
    <PubmedData>
      <ArticleIdList>
        <ArticleId IdType="pubmed">31415926</ArticleId>
        <ArticleId IdType="doi">10.1016/j.jbiores.2022.01.005</ArticleId>
        <ArticleId IdType="pmc">PMC9900123</ArticleId>
      </ArticleIdList>
    </PubmedData>
  </PubmedArticle>
</PubmedArticleSet>"#;

    let list = parse_pubmed_xml(pubmed_xml).expect("parse pubmed xml");
    assert_eq!(list.len(), 1);
    let r = &list[0];
    assert_eq!(r.pmid, "31415926");
    assert_eq!(r.doi, "10.1016/j.jbiores.2022.01.005");
    assert_eq!(r.month, Some(1));
    assert_eq!(r.day, Some(15));
    assert_eq!(r.pages, "105-108", "singkatan halaman NLM diperluas");
    assert_eq!(r.issn, "0378-1119");
    assert!(r.abstract_text.contains("BACKGROUND:"));
    assert_eq!(r.authors.len(), 3);
    assert!(
        r.authors[2].is_single_name,
        "CollectiveName menjadi literal"
    );

    let arxiv_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:arxiv="http://arxiv.org/schemas/atom">
  <title>ArXiv Query: id_list=2405.12345</title>
  <entry>
    <id>http://arxiv.org/abs/2405.12345v1</id>
    <updated>2024-05-21T10:00:00Z</updated>
    <published>2024-05-20T08:30:00Z</published>
    <title>Deteksi Dini Stunting Menggunakan Model Pembelajaran Mesin Ringan</title>
    <summary>Kami mengusulkan model ringan untuk klasifikasi risiko stunting
dari data antropometri balita.</summary>
    <author><name>Budi Prasetyo</name></author>
    <author><name>Masroni</name></author>
    <arxiv:doi>10.48550/arXiv.2405.12345</arxiv:doi>
    <arxiv:journal_ref>Jurnal Sains Data, Vol. 3 (2024)</arxiv:journal_ref>
  </entry>
</feed>"#;
    let arx_list = parse_arxiv_atom(arxiv_xml).expect("parse arxiv");
    assert_eq!(arx_list.len(), 1);
    let ar = &arx_list[0];
    assert_eq!(ar.arxiv_id, "2405.12345");
    assert_eq!(ar.year, Some(2024));
    assert_eq!(ar.authors.len(), 2);
    assert_eq!(ar.authors[1].family_name, "Masroni");
    assert!(
        ar.authors[1].is_single_name,
        "penulis satu kata tetap literal"
    );
    assert!(ar.title.contains("Stunting"));
    assert_eq!(ar.metadata_source, MetadataSource::Arxiv);
}

#[tokio::test]
async fn response_size_limit_blocks_oversized_payloads() {
    let server = MockServer::start().await;
    let big_payload = "x".repeat(2 * 1024 * 1024); // 2 MB
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string(big_payload))
        .mount(&server)
        .await;

    // max_http_response_mb = 1 MB -> 2 MB payload harus ditolak ResponseTooLarge.
    let client = LookupClient::with_endpoints(
        LookupCredentials::default(),
        test_endpoints(&server.uri()),
        None,
        Some(1),
        Some(10),
    )
    .expect("client");

    let url = format!("{}/big", server.uri());
    let err = client
        .get_bytes_limited(&url, "text/plain")
        .await
        .expect_err("harus ditolak karena > 1 MB");
    assert!(
        matches!(err, LookupError::ResponseTooLarge { .. }),
        "error aktual: {err}"
    );
    let _ = PathBuf::new();
}

#[test]
fn api_keys_are_host_scoped_and_bare_arxiv_detected() {
    let creds = LookupCredentials {
        polite_pool_email: "researcher@example.edu".to_string(),
        openalex_api_key: "oa-secret-test".to_string(),
        semantic_scholar_api_key: "s2-secret-test".to_string(),
    };
    let client = LookupClient::with_endpoints(
        creds,
        LookupEndpoints::default(),
        None,
        None,
        None,
    )
    .expect("client");

    // OpenAlex Bearer dikirim ke api.openalex.org, bukan ke host lain.
    let oa_h =
        client.extra_headers("https://api.openalex.org/works?search=test", "application/json");
    assert_eq!(
        oa_h.get(reqwest::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok()),
        Some("Bearer oa-secret-test")
    );
    let other_h = client.extra_headers("https://jurnal-asing.test/paper/123", "text/html");
    assert!(other_h.get(reqwest::header::AUTHORIZATION).is_none());
    assert!(
        other_h.get("x-api-key").is_none(),
        "x-api-key Semantic Scholar dilarang bocor ke situs pihak ketiga ber-path /paper/"
    );

    let s2_h = client.extra_headers(
        "https://api.semanticscholar.org/graph/v1/paper/DOI:10.1234/abc",
        "application/json",
    );
    assert_eq!(
        s2_h.get("x-api-key").and_then(|v| v.to_str().ok()),
        Some("s2-secret-test")
    );
    assert!(
        s2_h.get(reqwest::header::USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|u| u.contains("mailto:researcher@example.edu"))
    );

    assert!(matches!(
        crate::detect_identifier_input("2301.12345"),
        Some(crate::IdentifierKind::Arxiv(id)) if id == "2301.12345"
    ));
    assert!(matches!(
        crate::detect_identifier_input("2405.01234v2"),
        Some(crate::IdentifierKind::Arxiv(id)) if id == "2405.01234v2"
    ));
    assert!(crate::detect_identifier_input("12345").is_some()); // PMID
}

