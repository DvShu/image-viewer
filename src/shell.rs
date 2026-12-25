//! Platform shell actions behind the title-bar buttons: open in an editor,
//! delete, share, open with another app, and reveal in the file manager.

use std::path::Path;

use crate::i18n::tr;

#[derive(Debug)]
pub(crate) enum ShellError {
    /// The user dismissed the dialog. The UI stays quiet about this.
    Cancelled,
    /// The platform cannot perform this action.
    ///
    /// Only the non-Windows implementation reports it, so Windows builds see
    /// no constructor for the variant.
    #[cfg_attr(windows, allow(dead_code))]
    Unsupported,
    /// The action failed; the message is ready for the status bar.
    Failed(String),
}

pub(crate) type ShellResult = Result<(), ShellError>;

/// Native window handle for shell calls that take an owner window.
#[cfg(windows)]
pub(crate) fn window_hwnd(window: &gpui_kit::Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // GPUI's inherent `Window::window_handle` returns its own id, so call the
    // trait method explicitly to reach the native handle.
    HasWindowHandle::window_handle(window)
        .ok()
        .and_then(|handle| match handle.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
            _ => None,
        })
        .unwrap_or(0)
}

#[cfg(not(windows))]
pub(crate) fn window_hwnd(_window: &gpui_kit::Window) -> isize {
    0
}

/// Open the image in the system's registered editor.
pub(crate) fn edit_with(hwnd: isize, path: &Path) -> ShellResult {
    imp::edit_with(hwnd, path)
}

/// Move the image to the Recycle Bin where the platform supports it.
pub(crate) fn delete(hwnd: isize, path: &Path) -> ShellResult {
    imp::delete(hwnd, path)
}

/// Show the system share UI for the image.
pub(crate) fn share(hwnd: isize, path: &Path) -> ShellResult {
    imp::share(hwnd, path)
}

/// Show the system "open with" chooser for the image.
pub(crate) fn open_with(hwnd: isize, path: &Path) -> ShellResult {
    imp::open_with(hwnd, path)
}

/// Reveal the image in the platform file manager.
pub(crate) fn reveal(hwnd: isize, path: &Path) -> ShellResult {
    imp::reveal(hwnd, path)
}

/// Use the displayed BGRA frame (including unsaved rotations) for offline OCR.
#[cfg(windows)]
pub(crate) fn recognize_text(bgra: &[u8], width: u32, height: u32) -> Result<String, String> {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};

    // This runs on a background thread. Balance each successful RoInitialize
    // on that same thread after releasing the WinRT objects.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|error| error.to_string())?;
    let read = || -> windows::core::Result<String> {
        let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
        let max = OcrEngine::MaxImageDimension()?;
        // Scale large images to the engine limit and give small UI text more pixels.
        // Resampling operates on the four channels independently, preserving BGRA.
        let scale = (128. / width.min(height) as f32)
            .clamp(1., 3.)
            .min(max as f32 / width.max(height) as f32);
        let resized;
        let (bgra, width, height) = if scale != 1. {
            let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(width, height, bgra)
                .ok_or_else(|| {
                    windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG)
                })?;
            resized = image::imageops::resize(
                &source,
                (width as f32 * scale).round().max(1.) as u32,
                (height as f32 * scale).round().max(1.) as u32,
                image::imageops::FilterType::Triangle,
            );
            (
                resized.as_raw().as_slice(),
                resized.width(),
                resized.height(),
            )
        } else {
            (bgra, width, height)
        };
        let writer = DataWriter::new()?;
        writer.WriteBytes(bgra)?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            width as i32,
            height as i32,
        )?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        Ok(result.Text()?.to_string())
    };
    let result = read();
    unsafe { RoUninitialize() };
    result.map_err(|error| error.to_string())
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;

    use windows::ApplicationModel::DataTransfer::{
        DataPackage, DataRequestedEventArgs, DataTransferManager,
    };
    use windows::Storage::{IStorageItem, StorageFile};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
    use windows::Win32::UI::Shell::IDataTransferManagerInterop;
    use windows::core::{Error, HRESULT, HSTRING, Interface, Ref};
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOERRORUI, OAIF_ALLOW_REGISTRATION, OAIF_EXEC, OPENASINFO,
        SHFILEOPSTRUCTW, SHFileOperationW, SHOpenWithDialog, ShellExecuteW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    /// `HRESULT_FROM_WIN32(ERROR_CANCELLED)`: the user backed out of a dialog.
    const E_CANCELLED: u32 = 0x8007_04C7;

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    fn failed(message: impl Into<String>) -> ShellError {
        ShellError::Failed(message.into())
    }

    /// `ShellExecuteW` reports failure as a code that fits in a pointer's low bits.
    fn execute(hwnd: isize, verb: &str, path: &Path) -> Result<(), i32> {
        let verb = wide(std::path::Path::new(verb));
        let file = wide(path);
        let result = unsafe {
            ShellExecuteW(
                hwnd as *mut c_void,
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        let code = result as isize;
        if code <= 32 { Err(code as i32) } else { Ok(()) }
    }

    pub(super) fn edit_with(hwnd: isize, path: &Path) -> ShellResult {
        execute(hwnd, "edit", path)
            .or_else(|_| execute(hwnd, "open", path))
            .map_err(|code| {
                failed(format!(
                    "{} ({code})",
                    tr(
                        "无法打开外部编辑器",
                        "無法開啟外部編輯器",
                        "Could not open an external editor"
                    )
                ))
            })
    }

    pub(super) fn delete(hwnd: isize, path: &Path) -> ShellResult {
        let mut from = wide(path);
        from.push(0); // SHFileOperationW wants a double-null-terminated list.
        let mut operation = SHFILEOPSTRUCTW {
            hwnd: hwnd as *mut c_void,
            wFunc: FO_DELETE,
            pFrom: from.as_ptr(),
            pTo: std::ptr::null(),
            fFlags: (FOF_ALLOWUNDO | FOF_NOERRORUI) as u16,
            fAnyOperationsAborted: 0,
            hNameMappings: std::ptr::null_mut(),
            lpszProgressTitle: std::ptr::null(),
        };
        let code = unsafe { SHFileOperationW(&mut operation) };
        if operation.fAnyOperationsAborted != 0 {
            return Err(ShellError::Cancelled);
        }
        if code != 0 {
            return Err(failed(format!(
                "{} ({code})",
                tr("无法删除图片", "無法刪除圖片", "Could not delete the image")
            )));
        }
        Ok(())
    }

    pub(super) fn open_with(hwnd: isize, path: &Path) -> ShellResult {
        let file = wide(path);
        let info = OPENASINFO {
            pcszFile: file.as_ptr(),
            pcszClass: std::ptr::null(),
            oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_EXEC,
        };
        let code = unsafe { SHOpenWithDialog(hwnd as *mut c_void, &info) };
        if code < 0 {
            return Err(if code as u32 == E_CANCELLED {
                ShellError::Cancelled
            } else {
                failed(format!(
                    "{} (0x{:08X})",
                    tr(
                        "无法打开「打开方式」对话框",
                        "無法開啟「開啟方式」對話框",
                        "Could not open the Open with dialog"
                    ),
                    code as u32
                ))
            });
        }
        Ok(())
    }

    pub(super) fn reveal(hwnd: isize, path: &Path) -> ShellResult {
        // `explorer /select,` opens the folder with the file highlighted.
        let mut parameters = String::from("/select,");
        parameters.push_str(&path.display().to_string());
        let parameters: Vec<u16> = parameters.encode_utf16().chain(Some(0)).collect();
        let explorer: Vec<u16> = "explorer".encode_utf16().chain(Some(0)).collect();
        let result = unsafe {
            ShellExecuteW(
                hwnd as *mut c_void,
                std::ptr::null(),
                explorer.as_ptr(),
                parameters.as_ptr(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if result as isize <= 32 {
            return Err(failed(tr(
                "无法在文件夹中显示",
                "無法在資料夾中顯示",
                "Could not reveal the image in its folder",
            )));
        }
        Ok(())
    }

    // WinRT objects are apartment-threaded and not `Send`, so the pending
    // share state lives on the UI thread that creates it. The handler is
    // registered once and answers every later request from the same slot.
    thread_local! {
        static SHARE_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
        static SHARE_SESSION: RefCell<Option<ShareSession>> = const { RefCell::new(None) };
    }

    struct ShareSession {
        _manager: DataTransferManager,
        _token: i64,
    }

    pub(super) fn share(hwnd: isize, path: &Path) -> ShellResult {
        const SHARE_FAILED: (&str, &str, &str) = (
            "无法打开系统分享",
            "無法開啟系統分享",
            "Could not open the system share dialog",
        );

        // The app may run without an initialized COM apartment on this thread.
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        SHARE_PATH.with(|slot| *slot.borrow_mut() = Some(path.to_owned()));

        let interop: IDataTransferManagerInterop =
            windows::core::factory::<DataTransferManager, _>().map_err(|error| {
                failed(format!(
                    "{}: {error}",
                    tr(SHARE_FAILED.0, SHARE_FAILED.1, SHARE_FAILED.2)
                ))
            })?;
        let owner = HWND(hwnd as *mut c_void);

        SHARE_SESSION
            .with(|session| -> windows::core::Result<()> {
                let mut session = session.borrow_mut();
                if session.is_none() {
                    let manager: DataTransferManager = unsafe { interop.GetForWindow(owner) }?;
                    let handler = windows::Foundation::TypedEventHandler::new(on_data_requested);
                    let token = manager.DataRequested(&handler)?;
                    *session = Some(ShareSession {
                        _manager: manager,
                        _token: token,
                    });
                }
                Ok(())
            })
            .map_err(|error| {
                failed(format!(
                    "{}: {error}",
                    tr(SHARE_FAILED.0, SHARE_FAILED.1, SHARE_FAILED.2)
                ))
            })?;

        unsafe { interop.ShowShareUIForWindow(owner) }.map_err(|error| {
            failed(format!(
                "{}: {error}",
                tr(SHARE_FAILED.0, SHARE_FAILED.1, SHARE_FAILED.2)
            ))
        })
    }

    fn on_data_requested(
        _sender: Ref<DataTransferManager>,
        args: Ref<DataRequestedEventArgs>,
    ) -> windows::core::Result<()> {
        let request = args.ok()?.Request()?;
        let package = DataPackage::new()?;
        let path = SHARE_PATH
            .with(|slot| slot.borrow().clone())
            .ok_or_else(|| Error::new(HRESULT(0x8000_4005u32 as i32), "no image to share"))?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
        let item: IStorageItem = file.cast()?;
        // `Type::Default` for an interface is `Option<Self>`, which is what
        // `IIterable`'s `From<Vec<_>>` collects.
        let items: windows_collections::IIterable<IStorageItem> = vec![Some(item)].into();
        package.SetStorageItems(&items, true)?;
        request.SetData(&package)?;
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::process::Command;

    fn open(path: &Path) -> ShellResult {
        #[cfg(target_os = "macos")]
        let mut command = Command::new("open");
        #[cfg(not(target_os = "macos"))]
        let mut command = Command::new("xdg-open");
        command.arg(path);
        command
            .status()
            .map_err(|error| ShellError::Failed(error.to_string()))
            .map(|_| ())
    }

    pub(super) fn edit_with(_hwnd: isize, path: &Path) -> ShellResult {
        open(path)
    }

    pub(super) fn delete(_hwnd: isize, path: &Path) -> ShellResult {
        std::fs::remove_file(path).map_err(|error| ShellError::Failed(error.to_string()))
    }

    pub(super) fn share(_hwnd: isize, _path: &Path) -> ShellResult {
        Err(ShellError::Unsupported)
    }

    pub(super) fn open_with(_hwnd: isize, _path: &Path) -> ShellResult {
        Err(ShellError::Unsupported)
    }

    pub(super) fn reveal(_hwnd: isize, path: &Path) -> ShellResult {
        open(path.parent().unwrap_or(path))
    }
}
