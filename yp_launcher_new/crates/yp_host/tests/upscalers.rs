use std::io::{self, Cursor, Read};
use std::sync::{Arc, Mutex};

use yp_core::CancelToken;
use yp_host::upscalers::{
    self, FetchResponse, UpscalerError, UpscalerKind, UpscalerProgress,
};

fn pe_payload(size: usize) -> Vec<u8> {
    let mut data = vec![0x90u8; size.max(2)];
    data[0] = b'M';
    data[1] = b'Z';
    data
}

#[test]
fn dlss_download_verifies_pe_and_installs_atomically() {
    let dir = tempfile::tempdir().unwrap();
    let payload = pe_payload(256 * 1024);
    let expected = payload.clone();
    let progress = Arc::new(Mutex::new(Vec::<UpscalerProgress>::new()));
    let progress_sink = progress.clone();
    let cancel = CancelToken::new();

    assert!(!upscalers::is_installed(UpscalerKind::Dlss, dir.path()));

    upscalers::download_with(
        UpscalerKind::Dlss,
        dir.path(),
        &cancel,
        move |p| progress_sink.lock().unwrap().push(p),
        move |url, file| {
            assert_eq!(file, "nvngx_dlss.dll");
            assert_eq!(
                url,
                "https://raw.githubusercontent.com/NVIDIA/DLSS/v310.9.16/lib/Windows_x86_64/rel/nvngx_dlss.dll"
            );
            Ok(FetchResponse {
                status: 200,
                content_length: Some(payload.len() as u64),
                body: Box::new(Cursor::new(payload.clone())),
            })
        },
    )
    .unwrap();

    assert!(upscalers::is_installed(UpscalerKind::Dlss, dir.path()));
    assert!(!dir.path().join("nvngx_dlss.dll.tmp").exists());
    assert_eq!(std::fs::read(dir.path().join("nvngx_dlss.dll")).unwrap(), expected);

    let events = progress.lock().unwrap();
    assert!(events.len() >= 2);
    let last = events.last().unwrap();
    assert_eq!(last.total_downloaded, expected.len() as u64);
    assert_eq!(last.total_bytes, Some(expected.len() as u64));
    assert_eq!(last.fraction(), Some(1.0));
}

#[test]
fn fsr_requires_both_files_and_installs_both() {
    let dir = tempfile::tempdir().unwrap();
    let loader = pe_payload(40 * 1024);
    let upscaler = pe_payload(128 * 1024);
    let cancel = CancelToken::new();

    // Only loader present -> not installed.
    std::fs::write(dir.path().join("amd_fidelityfx_loader_dx12.dll"), &loader).unwrap();
    assert!(!upscalers::is_installed(UpscalerKind::Fsr, dir.path()));

    let seen_urls = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_clone = seen_urls.clone();
    let loader_c = loader.clone();
    let upscaler_c = upscaler.clone();

    upscalers::download_with(
        UpscalerKind::Fsr,
        dir.path(),
        &cancel,
        |_| {},
        move |url, file| {
            seen_clone.lock().unwrap().push(url.to_owned());
            let bytes = match file {
                "amd_fidelityfx_loader_dx12.dll" => loader_c.clone(),
                "amd_fidelityfx_upscaler_dx12.dll" => upscaler_c.clone(),
                other => panic!("unexpected file {other}"),
            };
            Ok(FetchResponse {
                status: 200,
                content_length: Some(bytes.len() as u64),
                body: Box::new(Cursor::new(bytes)),
            })
        },
    )
    .unwrap();

    assert!(upscalers::is_installed(UpscalerKind::Fsr, dir.path()));
    assert_eq!(
        std::fs::read(dir.path().join("amd_fidelityfx_loader_dx12.dll")).unwrap(),
        loader
    );
    assert_eq!(
        std::fs::read(dir.path().join("amd_fidelityfx_upscaler_dx12.dll")).unwrap(),
        upscaler
    );
    assert!(!dir.path().join("amd_fidelityfx_loader_dx12.dll.tmp").exists());
    assert!(!dir.path().join("amd_fidelityfx_upscaler_dx12.dll.tmp").exists());
    assert_eq!(
        *seen_urls.lock().unwrap(),
        vec![
            "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin/amd_fidelityfx_loader_dx12.dll",
            "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin/amd_fidelityfx_upscaler_dx12.dll",
        ]
    );
}

#[test]
fn non_200_status_fails_without_creating_dll_or_tmp() {
    let dir = tempfile::tempdir().unwrap();
    let cancel = CancelToken::new();

    let err = upscalers::download_with(
        UpscalerKind::Dlss,
        dir.path(),
        &cancel,
        |_| {},
        |_, _| {
            Ok(FetchResponse {
                status: 404,
                content_length: None,
                body: Box::new(Cursor::new(b"Not Found".to_vec())),
            })
        },
    )
    .unwrap_err();

    assert_eq!(
        err,
        UpscalerError::HttpStatus {
            file: "nvngx_dlss.dll".to_owned(),
            status: 404,
        }
    );
    assert!(!dir.path().join("nvngx_dlss.dll").exists());
    assert!(!dir.path().join("nvngx_dlss.dll.tmp").exists());
}

#[test]
fn non_pe_payload_such_as_lfs_pointer_is_rejected_and_cleaned_up() {
    let dir = tempfile::tempdir().unwrap();
    let cancel = CancelToken::new();
    let lfs_pointer = b"version https://git-lfs.github.com/spec/v1\noid sha256:0000\nsize 123\n";

    let err = upscalers::download_with(
        UpscalerKind::Dlss,
        dir.path(),
        &cancel,
        |_| {},
        |_, _| {
            Ok(FetchResponse {
                status: 200,
                content_length: Some(lfs_pointer.len() as u64),
                body: Box::new(Cursor::new(lfs_pointer.to_vec())),
            })
        },
    )
    .unwrap_err();

    assert_eq!(
        err,
        UpscalerError::InvalidPeHeader {
            file: "nvngx_dlss.dll".to_owned(),
        }
    );
    assert!(!dir.path().join("nvngx_dlss.dll").exists());
    assert!(!dir.path().join("nvngx_dlss.dll.tmp").exists());
}

#[test]
fn fsr_failure_on_second_file_leaves_no_partial_install_or_tmp() {
    let dir = tempfile::tempdir().unwrap();
    let cancel = CancelToken::new();

    let err = upscalers::download_with(
        UpscalerKind::Fsr,
        dir.path(),
        &cancel,
        |_| {},
        |_, file| match file {
            "amd_fidelityfx_loader_dx12.dll" => Ok(FetchResponse {
                status: 200,
                content_length: Some(1024),
                body: Box::new(Cursor::new(pe_payload(1024))),
            }),
            _ => Ok(FetchResponse {
                status: 503,
                content_length: None,
                body: Box::new(Cursor::new(Vec::new())),
            }),
        },
    )
    .unwrap_err();

    assert_eq!(
        err,
        UpscalerError::HttpStatus {
            file: "amd_fidelityfx_upscaler_dx12.dll".to_owned(),
            status: 503,
        }
    );
    assert!(!dir.path().join("amd_fidelityfx_loader_dx12.dll").exists());
    assert!(!dir.path().join("amd_fidelityfx_loader_dx12.dll.tmp").exists());
    assert!(!dir.path().join("amd_fidelityfx_upscaler_dx12.dll").exists());
    assert!(!dir.path().join("amd_fidelityfx_upscaler_dx12.dll.tmp").exists());
}

struct CancellingReader {
    data: Vec<u8>,
    offset: usize,
    cancel: CancelToken,
    cancel_after: usize,
}

impl Read for CancellingReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.offset >= self.data.len() {
            return Ok(0);
        }
        let n = buf.len().min(4096).min(self.data.len() - self.offset);
        buf[..n].copy_from_slice(&self.data[self.offset..self.offset + n]);
        self.offset += n;
        if self.offset >= self.cancel_after {
            self.cancel.cancel();
        }
        Ok(n)
    }
}

#[test]
fn cancelling_mid_download_cleans_up_tmp_and_leaves_no_dll() {
    let dir = tempfile::tempdir().unwrap();
    let cancel = CancelToken::new();
    let cancel_reader = cancel.clone();

    let err = upscalers::download_with(
        UpscalerKind::Dlss,
        dir.path(),
        &cancel,
        |_| {},
        move |_, _| {
            let data = pe_payload(64 * 1024);
            let len = data.len() as u64;
            Ok(FetchResponse {
                status: 200,
                content_length: Some(len),
                body: Box::new(CancellingReader {
                    data,
                    offset: 0,
                    cancel: cancel_reader.clone(),
                    cancel_after: 8192,
                }),
            })
        },
    )
    .unwrap_err();

    assert_eq!(err, UpscalerError::Cancelled);
    assert!(!dir.path().join("nvngx_dlss.dll").exists());
    assert!(!dir.path().join("nvngx_dlss.dll.tmp").exists());
}

#[test]
fn remove_deletes_only_the_requested_upscaler_dlls() {
    let dir = tempfile::tempdir().unwrap();
    let nams = dir.path().join("NAMS.exe");
    let dlss = dir.path().join("nvngx_dlss.dll");
    let fsr_loader = dir.path().join("amd_fidelityfx_loader_dx12.dll");
    let fsr_upscaler = dir.path().join("amd_fidelityfx_upscaler_dx12.dll");

    std::fs::write(&nams, pe_payload(64)).unwrap();
    std::fs::write(&dlss, pe_payload(64)).unwrap();
    std::fs::write(&fsr_loader, pe_payload(64)).unwrap();
    std::fs::write(&fsr_upscaler, pe_payload(64)).unwrap();

    assert_eq!(upscalers::remove(UpscalerKind::Fsr, dir.path()).unwrap(), 2);
    assert!(!fsr_loader.exists());
    assert!(!fsr_upscaler.exists());
    assert!(dlss.exists());
    assert!(nams.exists());

    assert_eq!(upscalers::remove(UpscalerKind::Dlss, dir.path()).unwrap(), 1);
    assert!(!dlss.exists());
    assert!(nams.exists());

    // Removing when already absent succeeds with 0.
    assert_eq!(upscalers::remove(UpscalerKind::Dlss, dir.path()).unwrap(), 0);
}
