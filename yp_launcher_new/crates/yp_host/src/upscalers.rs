use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use thiserror::Error;
use yp_core::{AppPaths, CancelToken};

pub const PE_MAGIC: [u8; 2] = *b"MZ";

const CHUNK_SIZE: usize = 64 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const READ_TIMEOUT: Duration = Duration::from_secs(60);

const DLSS_FILES: &[UpscalerFile] = &[UpscalerFile {
    file_name: "nvngx_dlss.dll",
    url: "https://raw.githubusercontent.com/NVIDIA/DLSS/v310.9.16/lib/Windows_x86_64/rel/nvngx_dlss.dll",
    approx_bytes: 48 * 1024 * 1024,
}];

const FSR_FILES: &[UpscalerFile] = &[
    UpscalerFile {
        file_name: "amd_fidelityfx_loader_dx12.dll",
        url: "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin/amd_fidelityfx_loader_dx12.dll",
        approx_bytes: 39 * 1024,
    },
    UpscalerFile {
        file_name: "amd_fidelityfx_upscaler_dx12.dll",
        url: "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin/amd_fidelityfx_upscaler_dx12.dll",
        approx_bytes: 55 * 1024 * 1024,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpscalerKind {
    Dlss,
    Fsr,
}

impl UpscalerKind {
    pub const ALL: [UpscalerKind; 2] = [UpscalerKind::Dlss, UpscalerKind::Fsr];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Dlss => "dlss",
            Self::Fsr => "fsr",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "dlss" => Some(Self::Dlss),
            "fsr" => Some(Self::Fsr),
            _ => None,
        }
    }

    pub const fn version(self) -> &'static str {
        match self {
            Self::Dlss => "v310.9.16",
            Self::Fsr => "v2.4.0",
        }
    }

    pub const fn files(self) -> &'static [UpscalerFile] {
        match self {
            Self::Dlss => DLSS_FILES,
            Self::Fsr => FSR_FILES,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpscalerFile {
    pub file_name: &'static str,
    pub url: &'static str,
    pub approx_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpscalerProgress {
    pub file_name: &'static str,
    pub file_index: usize,
    pub file_count: usize,
    pub file_downloaded: u64,
    pub file_total: Option<u64>,
    pub total_downloaded: u64,
    pub total_bytes: Option<u64>,
}

impl UpscalerProgress {
    pub fn fraction(&self) -> Option<f32> {
        let total = self.total_bytes.filter(|&total| total > 0)?;
        Some((self.total_downloaded as f64 / total as f64).clamp(0.0, 1.0) as f32)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UpscalerError {
    #[error("server returned HTTP {status} for {file}")]
    HttpStatus { file: String, status: u16 },
    #[error("{file} is not a valid Windows PE binary (missing MZ header)")]
    InvalidPeHeader { file: String },
    #[error("network error while downloading {file}: {detail}")]
    Network { file: String, detail: String },
    #[error("{file} is currently in use by a running game or NAMS process")]
    InUse { file: String },
    #[error("could not update {path}: {detail}")]
    Io { path: PathBuf, detail: String },
    #[error("download cancelled")]
    Cancelled,
}

pub struct FetchResponse {
    pub status: u16,
    pub content_length: Option<u64>,
    pub body: Box<dyn Read + Send>,
}

/// Returns the folder where NAMS probes for D3D12 super-resolution DLLs (next to `NAMS.exe`).
pub fn target_dir(paths: &AppPaths) -> &Path {
    &paths.runtime_dir
}

/// Checks whether every required DLL for `kind` is present in `target_dir`.
pub fn is_installed(kind: UpscalerKind, target_dir: &Path) -> bool {
    kind.files()
        .iter()
        .all(|file| target_dir.join(file.file_name).is_file())
}

fn temp_path(target_dir: &Path, file_name: &str) -> PathBuf {
    target_dir.join(format!("{file_name}.tmp"))
}

struct TempGuard {
    paths: Vec<PathBuf>,
}

impl TempGuard {
    fn new() -> Self {
        Self { paths: Vec::new() }
    }

    fn track(&mut self, path: PathBuf) {
        self.paths.push(path);
    }

    fn disarm(&mut self) {
        self.paths.clear();
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        for path in &self.paths {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn is_in_use_error(err: &io::Error) -> bool {
    if matches!(
        err.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ExecutableFileBusy
    ) {
        return true;
    }
    #[cfg(windows)]
    {
        // ERROR_ACCESS_DENIED (5), ERROR_SHARING_VIOLATION (32), ERROR_LOCK_VIOLATION (33)
        if matches!(err.raw_os_error(), Some(5 | 32 | 33)) {
            return true;
        }
    }
    false
}

fn map_fs_error(err: io::Error, file_name: &str, path: &Path) -> UpscalerError {
    if is_in_use_error(&err) {
        UpscalerError::InUse {
            file: file_name.to_owned(),
        }
    } else {
        UpscalerError::Io {
            path: path.to_path_buf(),
            detail: err.to_string(),
        }
    }
}

fn fetch_ureq(url: &str, file_name: &str) -> Result<FetchResponse, UpscalerError> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_body(Some(READ_TIMEOUT))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let response = agent
        .get(url)
        .header("User-Agent", format!("YoRHa-Protocol-Launcher/{}", yp_core::consts::APP_VERSION))
        .call()
        .map_err(|err| UpscalerError::Network {
            file: file_name.to_owned(),
            detail: err.to_string(),
        })?;
    let status = response.status().as_u16();
    let content_length = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok());
    let body = Box::new(response.into_body().into_reader());
    Ok(FetchResponse {
        status,
        content_length,
        body,
    })
}

/// Downloads all required DLLs for `kind` into `target_dir` using the official URLs.
pub fn download(
    kind: UpscalerKind,
    target_dir: &Path,
    cancel: &CancelToken,
    on_progress: impl FnMut(UpscalerProgress),
) -> Result<(), UpscalerError> {
    download_with(kind, target_dir, cancel, on_progress, fetch_ureq)
}

/// Downloads all required DLLs for `kind` into `target_dir` via a pluggable fetcher.
///
/// Each file is streamed into a `.tmp` file in `target_dir`, verified for HTTP 200 and the
/// Windows PE `MZ` header, and atomically renamed into place only after all files succeed.
pub fn download_with<F, P>(
    kind: UpscalerKind,
    target_dir: &Path,
    cancel: &CancelToken,
    mut on_progress: P,
    mut fetch: F,
) -> Result<(), UpscalerError>
where
    F: FnMut(&str, &str) -> Result<FetchResponse, UpscalerError>,
    P: FnMut(UpscalerProgress),
{
    if cancel.is_cancelled() {
        return Err(UpscalerError::Cancelled);
    }
    fs::create_dir_all(target_dir).map_err(|err| UpscalerError::Io {
        path: target_dir.to_path_buf(),
        detail: err.to_string(),
    })?;

    let files = kind.files();
    let mut staged: Vec<(&'static str, PathBuf, PathBuf)> = Vec::with_capacity(files.len());
    let mut guard = TempGuard::new();
    let mut completed_bytes: u64 = 0;

    for (index, spec) in files.iter().enumerate() {
        if cancel.is_cancelled() {
            return Err(UpscalerError::Cancelled);
        }

        let remaining_approx: u64 = files[index + 1..].iter().map(|f| f.approx_bytes).sum();
        on_progress(UpscalerProgress {
            file_name: spec.file_name,
            file_index: index,
            file_count: files.len(),
            file_downloaded: 0,
            file_total: Some(spec.approx_bytes),
            total_downloaded: completed_bytes,
            total_bytes: Some(completed_bytes.saturating_add(spec.approx_bytes).saturating_add(remaining_approx)),
        });

        let mut response = fetch(spec.url, spec.file_name)?;
        if response.status != 200 {
            return Err(UpscalerError::HttpStatus {
                file: spec.file_name.to_owned(),
                status: response.status,
            });
        }

        let tmp = temp_path(target_dir, spec.file_name);
        let _ = fs::remove_file(&tmp);
        guard.track(tmp.clone());

        let mut out = File::create(&tmp).map_err(|err| map_fs_error(err, spec.file_name, &tmp))?;
        let mut header = [0u8; 2];
        let mut header_len = 0usize;
        let mut file_downloaded: u64 = 0;
        let mut buf = [0u8; CHUNK_SIZE];

        let total_for_file = response.content_length;
        let aggregate_total = total_for_file
            .map(|len| completed_bytes.saturating_add(len).saturating_add(remaining_approx));

        loop {
            if cancel.is_cancelled() {
                drop(out);
                return Err(UpscalerError::Cancelled);
            }
            let read = response.body.read(&mut buf).map_err(|err| UpscalerError::Network {
                file: spec.file_name.to_owned(),
                detail: err.to_string(),
            })?;
            if read == 0 {
                break;
            }
            if header_len < PE_MAGIC.len() {
                let take = (PE_MAGIC.len() - header_len).min(read);
                header[header_len..header_len + take].copy_from_slice(&buf[..take]);
                header_len += take;
                if header_len == PE_MAGIC.len() && header != PE_MAGIC {
                    drop(out);
                    return Err(UpscalerError::InvalidPeHeader {
                        file: spec.file_name.to_owned(),
                    });
                }
            }
            out.write_all(&buf[..read])
                .map_err(|err| map_fs_error(err, spec.file_name, &tmp))?;
            file_downloaded = file_downloaded.saturating_add(read as u64);

            on_progress(UpscalerProgress {
                file_name: spec.file_name,
                file_index: index,
                file_count: files.len(),
                file_downloaded,
                file_total: total_for_file,
                total_downloaded: completed_bytes.saturating_add(file_downloaded),
                total_bytes: aggregate_total,
            });
        }

        if header_len < PE_MAGIC.len() || header != PE_MAGIC {
            drop(out);
            return Err(UpscalerError::InvalidPeHeader {
                file: spec.file_name.to_owned(),
            });
        }

        out.flush()
            .and_then(|()| out.sync_all())
            .map_err(|err| map_fs_error(err, spec.file_name, &tmp))?;
        drop(out);

        completed_bytes = completed_bytes.saturating_add(file_downloaded);
        staged.push((spec.file_name, tmp, target_dir.join(spec.file_name)));
    }

    if cancel.is_cancelled() {
        return Err(UpscalerError::Cancelled);
    }

    for (file_name, tmp, dest) in staged {
        fs::rename(&tmp, &dest).map_err(|err| map_fs_error(err, file_name, &dest))?;
    }
    guard.disarm();
    Ok(())
}

/// Deletes only the DLL(s) belonging to `kind` from `target_dir`.
pub fn remove(kind: UpscalerKind, target_dir: &Path) -> Result<usize, UpscalerError> {
    let mut removed = 0usize;
    for spec in kind.files() {
        let tmp = temp_path(target_dir, spec.file_name);
        let _ = fs::remove_file(&tmp);

        let dest = target_dir.join(spec.file_name);
        match fs::remove_file(&dest) {
            Ok(()) => removed += 1,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(map_fs_error(err, spec.file_name, &dest)),
        }
    }
    Ok(removed)
}
