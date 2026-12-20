use vx_starlark::StarlarkProvider;

const PROVIDER: &str = r#"
name = "rez-test"
description = "Rez integrity test provider"
runtimes = [{"name": "rez-test", "executable": "rez-test"}]

def download_url(_ctx, _version):
    return {
        "__type": "rez_bundle_asset",
        "supported": True,
        "url": "https://assets.example.test/rez.tar.zst",
        "checksum_url": "https://assets.example.test/rez.tar.zst.sha256",
        "index_url": "https://assets.example.test/index.json",
    }
"#;

#[tokio::test]
async fn rez_asset_descriptor_preserves_integrity_sources() {
    let provider = StarlarkProvider::from_content("rez-test", PROVIDER)
        .await
        .unwrap();
    let platform = vx_starlark::context::PlatformInfo::current();
    let descriptor = provider
        .download_descriptor_for_runtime("1.59.0", None, Some(&platform))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(descriptor.url, "https://assets.example.test/rez.tar.zst");
    assert_eq!(
        descriptor.checksum_url.as_deref(),
        Some("https://assets.example.test/rez.tar.zst.sha256")
    );
    assert_eq!(
        descriptor.index_url.as_deref(),
        Some("https://assets.example.test/index.json")
    );
}

#[tokio::test]
async fn unsupported_rez_asset_is_rejected_before_download() {
    let provider = StarlarkProvider::from_content(
        "rez-test",
        &PROVIDER.replace(
            "\"supported\": True",
            "\"supported\": False, \"reason\": \"unsupported target\"",
        ),
    )
    .await
    .unwrap();
    let result = provider
        .download_descriptor_for_runtime(
            "1.59.0",
            None,
            Some(&vx_starlark::context::PlatformInfo::current()),
        )
        .await;
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("unsupported target")
    );
}
