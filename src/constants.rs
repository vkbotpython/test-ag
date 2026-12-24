pub const VERSION: &str = "1.4.0";
pub const MIN_AG_VERSION: &str = "2.5.5";
pub const MIN_ANTIGRAVITY_VERSION: &str = "2.15.0";
pub const DOWNLOAD_URL: &str = "https://antigravity.google/download";

// Единственное место, где хранится GUID установщика Antigravity IDE
pub const AG_REGISTRY_SUBKEY: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{AA73B3E3-C6C8-45C8-B1DC-4AE56C751432}_is1";

pub const GITLAB_REPO: &str = "avencores/open-antigravity-patcher";
pub const REPOSITORY_URL: &str = "https://gitlab.com/avencores/open-antigravity-patcher";
pub const ISSUES_URL: &str = "https://gitlab.com/avencores/open-antigravity-patcher/-/issues";
pub const SOURCEFORGE_PROJECT_URL: &str = "https://sourceforge.net/p/open-antigravity-patcher/";
pub const SOURCEFORGE_FILES_URL: &str =
    "https://sourceforge.net/projects/open-antigravity-patcher/files/";
pub const SOURCEFORGE_RSS_URL: &str =
    "https://sourceforge.net/projects/open-antigravity-patcher/rss?path=/";
pub const RELEASES_URL: &str = SOURCEFORGE_FILES_URL;
pub const GOIDA_VPN_URL: &str = "https://gitlab.com/avencores/goida-vpn-configs";

// Вышестоящие проекты, на основе которых построен патчер
pub const ELIGIBILITY_PATCHER_URL: &str =
    "https://github.com/QNIX-Dev/eligibility-antigravity-patcher";
pub const AG_UNBLOCK_RS_URL: &str = "https://github.com/kilobyt1/ag-unblock-rs";
