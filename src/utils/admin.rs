use std::process::Command;

pub fn is_admin() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        unsafe {
            let mut token = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut size = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                &mut elevation as *mut _ as *mut _,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut size,
            );
            CloseHandle(token);
            ok != 0 && elevation.TokenIsElevated != 0
        }
    }
    #[cfg(unix)]
    {
        unsafe { libc::getuid() == 0 }
    }
    #[cfg(not(any(windows, unix)))]
    {
        false
    }
}

/// Автоматическое повышение прав (UAC на Windows).
pub fn run_as_admin() -> bool {
    #[cfg(windows)]
    {
        if is_admin() {
            return true;
        }
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOW;
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(_) => return false,
        };
        let args = std::env::args()
            .skip(1)
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(" ");
        let verb: Vec<u16> = "runas\0".encode_utf16().collect();
        let file: Vec<u16> = exe.to_string_lossy().encode_utf16().chain([0]).collect();
        let params: Vec<u16> = args.encode_utf16().chain([0]).collect();
        let ret = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                params.as_ptr(),
                std::ptr::null(),
                SW_SHOW,
            )
        };
        (ret as isize) > 32
    }
    #[cfg(not(windows))]
    {
        true
    }
}

pub fn terminate_processes(names: &[&str]) -> bool {
    let mut success = false;
    for name in names {
        #[cfg(windows)]
        {
            let exec_name = if name.to_lowercase().ends_with(".exe") {
                (*name).to_string()
            } else {
                format!("{name}.exe")
            };
            if let Ok(res) = Command::new("taskkill")
                .args(["/F", "/IM", &exec_name])
                .output()
            {
                if res.status.success() {
                    success = true;
                }
            }
        }
        #[cfg(not(windows))]
        {
            if let Ok(res) = Command::new("pkill").args(["-f", name]).output() {
                if res.status.success() {
                    success = true;
                }
            }
        }
    }
    success
}
