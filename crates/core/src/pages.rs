//! Pages of Windows settings beyond the main ones, and the classic tools, with words people type for them.
//! The addresses are those Microsoft documents for `ms-settings:`. A page the computer has no use for opens the start of the settings.
use crate::search::{self, fold};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Screen,
    Sound,
    Network,
    Device,
    App,
    Look,
    Account,
    Time,
    Game,
    Access,
    Privacy,
    System,
    Update,
    /// Not a page of the settings, but a tool that came before them.
    Tool,
}
use Kind::*;

/// Name, other words for it, address.
pub const MORE: &[(Kind, &str, &str, &str)] = &[
    (Screen, "Advanced display", "refresh rate hz hertz monitor info information 144hz 120hz 60hz bit depth", "ms-settings:display-advanced"),
    (Screen, "Graphics settings", "gpu performance hags hardware accelerated scheduling vrr", "ms-settings:display-advancedgraphics"),
    (Screen, "Default graphics settings", "gpu hags hardware accelerated scheduling", "ms-settings:display-advancedgraphics-default"),
    (Screen, "Projecting to this PC", "miracast wireless display cast", "ms-settings:project"),
    (Screen, "Video playback", "hdr streaming video enhance", "ms-settings:videoplayback"),
    (Sound, "Volume mixer", "app volume audio output", "ms-settings:apps-volume"),
    (Sound, "Sound devices", "audio speakers headphones microphone", "ms-settings:sound-devices"),
    (Sound, "Default microphone", "input audio mic properties", "ms-settings:sound-defaultinputproperties"),
    (Sound, "Default audio output", "speakers headphones sound properties", "ms-settings:sound-defaultoutputproperties"),
    (Network, "Advanced network settings", "adapter reset internet", "ms-settings:network-advancedsettings"),
    (Network, "Network status", "internet connection properties ip address", "ms-settings:network-status"),
    (Network, "VPN", "virtual private network", "ms-settings:network-vpn"),
    (Network, "Proxy", "internet server", "ms-settings:network-proxy"),
    (Network, "Ethernet", "lan cable wired network dns ip address", "ms-settings:network-ethernet"),
    (Network, "Mobile hotspot", "tethering share internet wifi", "ms-settings:network-mobilehotspot"),
    (Network, "Airplane mode", "flight wireless", "ms-settings:network-airplanemode"),
    (Network, "Manage known networks", "wifi saved forget password", "ms-settings:network-wifisettings"),
    (Network, "Cellular and SIM", "mobile data", "ms-settings:network-cellular"),
    (Network, "Dial-up", "modem", "ms-settings:network-dialup"),
    (Device, "Connected devices", "peripherals", "ms-settings:connecteddevices"),
    (Device, "Cameras", "webcam", "ms-settings:camera"),
    (Device, "Touchpad", "trackpad gestures scrolling", "ms-settings:devices-touchpad"),
    (Device, "Touch", "touchscreen gestures", "ms-settings:devices-touch"),
    (Device, "Pen and Windows Ink", "stylus", "ms-settings:pen"),
    (Device, "Typing", "autocorrect spelling keyboard suggestions", "ms-settings:typing"),
    (Device, "USB", "notifications charging", "ms-settings:usb"),
    (Device, "AutoPlay", "usb drive memory card", "ms-settings:autoplay"),
    (Device, "Phone Link", "mobile devices android iphone", "ms-settings:mobile-devices"),
    (App, "Optional features", "windows components install add", "ms-settings:optionalfeatures"),
    (App, "Apps for websites", "links open", "ms-settings:appsforwebsites"),
    (Look, "Personalization", "personalisation customize customise theme", "ms-settings:personalization"),
    (Look, "Themes", "dark mode light desktop icons cursor", "ms-settings:themes"),
    (Look, "Lock screen", "screensaver screen saver timeout picture", "ms-settings:lockscreen"),
    (Look, "Start menu", "personalization layout", "ms-settings:personalization-start"),
    (Look, "Folders on Start", "start menu documents downloads", "ms-settings:personalization-start-places"),
    (Look, "Fonts", "text typeface install", "ms-settings:fonts"),
    (Look, "Dynamic Lighting", "rgb led", "ms-settings:personalization-lighting"),
    (Look, "Text input", "emoji keyboard theme", "ms-settings:personalization-textinput"),
    (Look, "Touch keyboard", "on-screen osk", "ms-settings:personalization-touchkeyboard"),
    (Look, "Device usage", "gaming school creativity", "ms-settings:deviceusage"),
    (Account, "Sign-in options", "password pin windows hello fingerprint face login", "ms-settings:signinoptions"),
    (Account, "Email and accounts", "mail account add", "ms-settings:emailandaccounts"),
    (Account, "Family and other users", "add user account child", "ms-settings:otherusers"),
    (Account, "Access work or school", "domain organization account", "ms-settings:workplace"),
    (Account, "Windows backup and sync", "onedrive settings", "ms-settings:sync"),
    (Time, "Region", "country format currency", "ms-settings:regionformatting"),
    (Time, "Speech", "voice language", "ms-settings:speech"),
    (Game, "Game Bar", "xbox overlay controller", "ms-settings:gaming-gamebar"),
    (Game, "Game captures", "dvr recording clips screen record", "ms-settings:gaming-gamedvr"),
    (Game, "Game Mode", "gaming performance fps", "ms-settings:gaming-gamemode"),
    (Access, "Text size", "bigger font accessibility display", "ms-settings:easeofaccess-display"),
    (Access, "Visual effects", "animations transparency scrollbars accessibility", "ms-settings:easeofaccess-visualeffects"),
    (Access, "Mouse pointer and touch", "cursor size colour color accessibility", "ms-settings:easeofaccess-mousepointer"),
    (Access, "Text cursor", "caret indicator accessibility", "ms-settings:easeofaccess-cursor"),
    (Access, "Magnifier", "zoom accessibility", "ms-settings:easeofaccess-magnifier"),
    (Access, "Colour filters", "color blind grayscale accessibility", "ms-settings:easeofaccess-colorfilter"),
    (Access, "Contrast themes", "high contrast accessibility", "ms-settings:easeofaccess-highcontrast"),
    (Access, "Narrator", "screen reader accessibility", "ms-settings:easeofaccess-narrator"),
    (Access, "Mono audio", "accessibility sound flash", "ms-settings:easeofaccess-audio"),
    (Access, "Captions", "subtitles accessibility closed live", "ms-settings:easeofaccess-closedcaptioning"),
    (Access, "Hearing devices", "hearing aids accessibility", "ms-settings:easeofaccess-hearingaids"),
    (Access, "Voice access", "speech recognition dictation accessibility", "ms-settings:easeofaccess-speechrecognition"),
    (Access, "Mouse keys", "accessibility numpad", "ms-settings:easeofaccess-mouse"),
    (Access, "Eye control", "accessibility tracker", "ms-settings:easeofaccess-eyecontrol"),
    (Privacy, "Location privacy", "gps permission", "ms-settings:privacy-location"),
    (Privacy, "Camera privacy", "webcam permission access", "ms-settings:privacy-webcam"),
    (Privacy, "Microphone privacy", "mic permission access", "ms-settings:privacy-microphone"),
    (Privacy, "Notification privacy", "permission access", "ms-settings:privacy-notifications"),
    (Privacy, "Diagnostics and feedback", "telemetry data", "ms-settings:privacy-feedback"),
    (Privacy, "Activity history", "privacy timeline", "ms-settings:privacy-activityhistory"),
    (Privacy, "Speech privacy", "online recognition permission", "ms-settings:privacy-speech"),
    (Privacy, "Inking and typing privacy", "dictionary permission", "ms-settings:privacy-speechtyping"),
    (Privacy, "Voice activation", "privacy permission", "ms-settings:privacy-voiceactivation"),
    (Privacy, "Account info privacy", "permission access", "ms-settings:privacy-accountinfo"),
    (Privacy, "Contacts privacy", "permission access", "ms-settings:privacy-contacts"),
    (Privacy, "Calendar privacy", "permission access", "ms-settings:privacy-calendar"),
    (Privacy, "Phone calls privacy", "permission access", "ms-settings:privacy-phonecalls"),
    (Privacy, "Call history privacy", "permission access", "ms-settings:privacy-callhistory"),
    (Privacy, "Email privacy", "permission access", "ms-settings:privacy-email"),
    (Privacy, "Tasks privacy", "permission access", "ms-settings:privacy-tasks"),
    (Privacy, "Messaging privacy", "permission access sms", "ms-settings:privacy-messaging"),
    (Privacy, "Radios privacy", "bluetooth permission access", "ms-settings:privacy-radios"),
    (Privacy, "Other devices privacy", "permission access", "ms-settings:privacy-customdevices"),
    (Privacy, "App diagnostics privacy", "permission access", "ms-settings:privacy-appdiagnostics"),
    (Privacy, "Automatic file downloads", "privacy onedrive permission", "ms-settings:privacy-automaticfiledownloads"),
    (Privacy, "Documents privacy", "folder permission access", "ms-settings:privacy-documents"),
    (Privacy, "Downloads folder privacy", "permission access", "ms-settings:privacy-downloadsfolder"),
    (Privacy, "Music library privacy", "permission access", "ms-settings:privacy-musiclibrary"),
    (Privacy, "Pictures privacy", "photos permission access", "ms-settings:privacy-pictures"),
    (Privacy, "Videos privacy", "permission access", "ms-settings:privacy-videos"),
    (Privacy, "File system privacy", "permission access", "ms-settings:privacy-broadfilesystemaccess"),
    (Privacy, "Search permissions", "safesearch cloud history", "ms-settings:search-permissions"),
    (Privacy, "Searching Windows", "index indexing", "ms-settings:search"),
    (System, "Notifications", "do not disturb alerts banners", "ms-settings:notifications"),
    (System, "Focus assist", "do not disturb quiet hours", "ms-settings:quiethours"),
    (System, "Multitasking", "snap windows alt tab virtual desktops", "ms-settings:multitasking"),
    (System, "Clipboard settings", "history sync copy paste", "ms-settings:clipboard"),
    (System, "Remote Desktop", "rdp", "ms-settings:remotedesktop"),
    (System, "Nearby sharing", "shared experiences devices", "ms-settings:crossdevice"),
    (System, "Battery saver", "energy saver laptop", "ms-settings:batterysaver"),
    (System, "Battery usage", "energy laptop apps", "ms-settings:batterysaver-usagedetails"),
    (System, "Energy recommendations", "power saving", "ms-settings:energyrecommendations"),
    (System, "Presence sensing", "wake lock", "ms-settings:presence"),
    (System, "Storage Sense", "clean up cleanup temporary files free space", "ms-settings:storagepolicies"),
    (System, "Cleanup recommendations", "storage free space temporary files", "ms-settings:storagerecommendations"),
    (System, "Disks and volumes", "partition format drive ssd", "ms-settings:disksandvolumes"),
    (System, "Where new content is saved", "default save locations drive", "ms-settings:savelocations"),
    (System, "Device encryption", "bitlocker", "ms-settings:deviceencryption"),
    (System, "Activation", "license licence product key", "ms-settings:activation"),
    (System, "For developers", "developer mode", "ms-settings:developers"),
    (System, "Find my device", "lost location", "ms-settings:findmydevice"),
    (System, "Kiosk", "assigned access", "ms-settings:assignedaccess"),
    (Update, "Recovery", "reset this pc go back advanced startup reinstall", "ms-settings:recovery"),
    (Update, "Troubleshoot", "fix problems troubleshooter", "ms-settings:troubleshoot"),
    (Update, "Update history", "windows uninstall updates", "ms-settings:windowsupdate-history"),
    (Update, "Optional updates", "windows drivers", "ms-settings:windowsupdate-optionalupdates"),
    (Update, "Advanced update options", "windows", "ms-settings:windowsupdate-options"),
    (Update, "Active hours", "windows update restart", "ms-settings:windowsupdate-activehours"),
    (Update, "Delivery optimization", "windows update bandwidth", "ms-settings:delivery-optimization"),
    (Update, "Windows Insider Program", "beta preview dev", "ms-settings:windowsinsider"),
    (Tool, "Control Panel", "classic settings", "control.exe"),
    (Tool, "Device Manager", "drivers hardware", "devmgmt.msc"),
    (Tool, "Disk Management", "partition format drive volume", "diskmgmt.msc"),
    (Tool, "Services", "background windows", "services.msc"),
    (Tool, "Event Viewer", "logs errors crash", "eventvwr.msc"),
    (Tool, "Task Scheduler", "scheduled", "taskschd.msc"),
    (Tool, "Computer Management", "admin tools", "compmgmt.msc"),
    (Tool, "System Information", "msinfo specs hardware", "msinfo32.exe"),
    (Tool, "System Configuration", "msconfig boot safe mode", "msconfig.exe"),
    (Tool, "Resource Monitor", "cpu memory disk network", "resmon.exe"),
    (Tool, "DirectX Diagnostic Tool", "dxdiag graphics", "dxdiag.exe"),
    (Tool, "Disk Cleanup", "free space temporary files", "cleanmgr.exe"),
    (Tool, "Network connections", "adapter dns ip ethernet classic", "ncpa.cpl"),
    (Tool, "Power options", "power plan classic", "powercfg.cpl"),
    (Tool, "Sound control panel", "playback recording devices classic", "mmsys.cpl"),
    (Tool, "Programs and Features", "uninstall classic", "appwiz.cpl"),
    (Tool, "Mouse properties", "pointer precision acceleration classic", "main.cpl"),
    (Tool, "Advanced system settings", "environment variables performance virtual memory page file", "SystemPropertiesAdvanced.exe"),
    (Tool, "System protection", "restore point", "SystemPropertiesProtection.exe"),
];

/// Folders everybody has. Windows knows where they are, also when they were moved.
pub const FOLDERS: &[(&str, &str, &str)] = &[
    ("Downloads", "downloaded files folder", "shell:Downloads"),
    ("Documents", "my files folder", "shell:Personal"),
    ("Desktop", "folder", "shell:Desktop"),
    ("Pictures", "photos images folder", "shell:My Pictures"),
    ("Screenshots", "screen captures pictures folder", "shell:Screenshots"),
    ("Music", "songs folder", "shell:My Music"),
    ("Videos", "movies folder", "shell:My Video"),
    ("This PC", "my computer drives disks", "shell:MyComputerFolder"),
    ("Recycle Bin", "trash deleted files restore", "shell:RecycleBinFolder"),
    ("Startup folder", "autostart programs", "shell:Startup"),
    ("Home folder", "user profile", "shell:Profile"),
];

/// Other words for the main pages, by address.
const ALSO: &[(&str, &str)] = &[
    ("ms-settings:display", "resolution scale brightness hdr monitor screen rotation orientation"),
    ("ms-settings:sound", "audio volume speakers"),
    ("ms-settings:network", "internet"),
    ("ms-settings:network-wifi", "wifi wireless internet"),
    ("ms-settings:personalization-background", "background desktop picture"),
    ("ms-settings:personalization-colors", "colors accent dark mode light transparency"),
    ("ms-settings:appsfeatures", "uninstall remove programs"),
    ("ms-settings:defaultapps", "browser open with file types"),
    ("ms-settings:startupapps", "boot login autostart"),
    ("ms-settings:windowsupdate", "check for updates"),
    ("ms-settings:powersleep", "battery screen timeout hibernate"),
    ("ms-settings:storagesense", "disk space drive"),
    ("ms-settings:mousetouchpad", "speed pointer cursor scrolling"),
    ("ms-settings:regionlanguage", "keyboard layout"),
    ("ms-settings:dateandtime", "clock time zone timezone"),
    ("ms-settings:easeofaccess-keyboard", "sticky keys accessibility"),
    ("windowsdefender:", "antivirus virus defender firewall"),
    ("ms-settings:nightlight", "blue light warm"),
    ("ms-settings:about", "specs ram processor rename windows version system"),
];
pub fn also(url: &str) -> &'static str {
    ALSO.iter().find(|a| a.0 == url).map_or("", |a| a.1)
}

/// How well a page fits: by its name as anything else, or by the other words for it. Those have to be typed from their
/// beginning, otherwise every page would turn up for everything.
pub fn score(query: &str, name: &str, also: &str) -> Option<i32> {
    // One letter says too little.
    if query.trim().chars().count() < 2 {
        return None;
    }
    let by_name = search::score(query, name).filter(|s| *s > 400);
    let low = |s: &str| s.chars().map(fold).collect::<String>();
    let all: Vec<String> = name.split_whitespace().chain(also.split_whitespace()).map(low).collect();
    let (mut n, mut sum) = (0, 0);
    let by_word = query.split_whitespace().map(low).try_for_each(|q| {
        let whole = all.contains(&q);
        n += 1;
        sum += if whole { 560 } else { 480 };
        (whole || q.chars().count() >= 3 && all.iter().any(|w| w.starts_with(&q))).then_some(())
    });
    by_name.max(by_word.filter(|_| n > 0).map(|_| sum / n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    fn best(q: &str) -> &'static str {
        MORE.iter().filter_map(|p| Some((score(q, p.1, p.2)?, p.1))).max_by_key(|p| p.0).map_or("", |p| p.1)
    }
    #[test]
    fn what_people_type() {
        for (q, page) in [
            ("advanced display", "Advanced display"),
            ("adv disp", "Advanced display"),
            ("advanced display info", "Advanced display"),
            ("refresh rate", "Advanced display"),
            ("hz", "Advanced display"),
            ("vpn", "VPN"),
            ("bitlocker", "Device encryption"),
            ("device man", "Device Manager"),
            ("environment variables", "Advanced system settings"),
            ("game mode", "Game Mode"),
        ] {
            assert_eq!(best(q), page, "{q}");
        }
        assert_eq!([best(""), best("  "), best("zzzz"), best("x")], [""; 4]);
        assert!(score("uninstall", "Installed apps", also("ms-settings:appsfeatures")).is_some());
        assert!(score("notepad", "Notifications", "").is_none());
    }
    #[test]
    fn every_page_is_there_once() {
        let (mut names, mut urls) = (HashSet::new(), HashSet::new());
        for (kind, name, _, url) in MORE {
            assert!(names.insert(name.to_lowercase()) && urls.insert(url), "{name}");
            assert_eq!(*kind != Tool, url.starts_with("ms-settings:"), "{name}");
        }
    }
}
