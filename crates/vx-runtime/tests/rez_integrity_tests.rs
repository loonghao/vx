use std::path::Path;
use std::sync::Arc;

use anyhow::{Result, bail};
use async_trait::async_trait;
use vx_runtime::manifest_runtime::DownloadDescriptor;
use vx_runtime::{
    Ecosystem, HttpClient, Installer, ManifestDrivenRuntime, ProviderSource, RealFileSystem,
    RealPathProvider, RuntimeContext,
};

#[derive(Debug)]
struct NoopHttp;

#[async_trait]
impl HttpClient for NoopHttp {
    async fn get(&self, _: &str) -> Result<String> {
        bail!("offline")
    }
    async fn get_json_value(&self, _: &str) -> Result<serde_json::Value> {
        bail!("offline")
    }
    async fn download(&self, _: &str, _: &Path) -> Result<()> {
        bail!("offline")
    }
    async fn download_with_progress(
        &self,
        _: &str,
        _: &Path,
        _: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> Result<()> {
        bail!("offline")
    }
}

#[derive(Debug)]
struct RecordingInstaller;

#[async_trait]
impl Installer for RecordingInstaller {
    async fn extract(&self, _: &Path, _: &Path) -> Result<()> {
        Ok(())
    }
    async fn download_and_extract(&self, _: &str, dest: &Path) -> Result<()> {
        std::fs::create_dir_all(dest)?;
        Ok(())
    }
}

#[derive(Debug)]
struct FailingInstaller;

#[async_trait]
impl Installer for FailingInstaller {
    async fn extract(&self, _: &Path, _: &Path) -> Result<()> {
        bail!("checksum mismatch")
    }
    async fn download_and_extract(&self, _: &str, _: &Path) -> Result<()> {
        bail!("checksum mismatch")
    }
}

fn context(base: &Path, installer: Arc<dyn Installer>) -> RuntimeContext {
    RuntimeContext::new(
        Arc::new(RealPathProvider::with_base_dir(base)),
        Arc::new(NoopHttp),
        Arc::new(RealFileSystem::new()),
        installer,
    )
}

fn runtime() -> ManifestDrivenRuntime {
    ManifestDrivenRuntime::new("rez-test", "rez-test", ProviderSource::BuiltIn)
        .with_ecosystem(Ecosystem::Generic)
        .with_download_descriptor_fn(Arc::new(|_, _| {
            Box::pin(async {
                Ok(Some(DownloadDescriptor {
                    url: "https://assets.example.test/rez.tar.zst".into(),
                    checksum_url: Some("https://assets.example.test/rez.tar.zst.sha256".into()),
                    index_url: Some("https://assets.example.test/index.json".into()),
                }))
            })
        }))
}

#[tokio::test]
async fn verified_install_can_be_reused_without_downloading() {
    let temp = tempfile::tempdir().unwrap();
    let runtime = runtime();
    let first = context(temp.path(), Arc::new(RecordingInstaller));
    runtime.install_impl("1.59.0", &first).await.unwrap();

    let second = context(temp.path(), Arc::new(FailingInstaller));
    let result = runtime.install_impl("1.59.0", &second).await;
    assert!(result.is_ok(), "verified cache should be reusable offline");
}

#[tokio::test]
async fn failed_verified_install_does_not_leave_cache_directory() {
    let temp = tempfile::tempdir().unwrap();
    let runtime = runtime();
    let ctx = context(temp.path(), Arc::new(FailingInstaller));
    assert!(runtime.install_impl("1.59.0", &ctx).await.is_err());
    let path = ctx.paths.version_store_dir("rez-test", "1.59.0");
    assert!(
        !path.exists(),
        "failed integrity install must be cleaned up"
    );
}
