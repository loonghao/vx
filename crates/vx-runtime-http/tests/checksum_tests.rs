use std::io::{Cursor, Read, Write};
use std::net::TcpListener;
use std::thread;

use anyhow::Result;
use sha2::{Digest, Sha256};
use vx_runtime::Installer;
use vx_runtime_http::RealInstaller;

fn archive_bytes() -> Vec<u8> {
    let mut output = Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut output);
    zip.start_file("bin/rez", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"rez").unwrap();
    zip.finish().unwrap();
    output.into_inner()
}

fn serve(archive: Vec<u8>, checksum: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 2048];
            let size = stream.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..size]);
            let body = if request.contains("/artifact.sha256") {
                checksum.as_bytes().to_vec()
            } else {
                archive.clone()
            };
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    address
}

async fn install_with_checksum(expected: String) -> Result<(bool, bool)> {
    let archive = archive_bytes();
    let base = serve(archive.clone(), format!("{}  artifact.zip\n", expected));
    let temp = tempfile::tempdir()?;
    let destination = temp.path().join("rez");
    let mut metadata = std::collections::HashMap::new();
    metadata.insert(
        "checksum_url".to_string(),
        format!("{base}/artifact.sha256"),
    );
    let installer = RealInstaller::new();
    let result = installer
        .download_with_layout(&format!("{base}/artifact.zip"), &destination, &metadata)
        .await;
    Ok((result.is_ok(), destination.join("bin/rez").exists()))
}

#[tokio::test]
async fn matching_archive_digest_is_verified_before_extract() {
    let archive = archive_bytes();
    let expected = Sha256::digest(&archive)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (success, extracted) = install_with_checksum(expected).await.unwrap();
    assert!(success);
    assert!(extracted);
}

#[tokio::test]
async fn mismatched_archive_digest_is_rejected_before_extract() {
    let (success, extracted) = install_with_checksum("0".repeat(64)).await.unwrap();
    assert!(!success);
    assert!(!extracted);
}
