// The desktop Studio runs on, for the few words and shapes that differ: the Mac's menu bar is
// Windows' and Linux's tray, its shortcuts use ⌘, and its window keeps the system's own buttons.

const ua = typeof navigator === 'undefined' ? '' : navigator.userAgent;

/** WKWebView (the Mac app) and Safari say "Macintosh"; WebView2 and WebKitGTK don't. */
export const isMac = /Macintosh|Mac OS X/.test(ua);
export const OS_NAME = isMac ? 'macOS' : /Linux/.test(ua) ? 'Linux' : 'Windows';
/** Where Studio keeps running with its window closed. */
export const TRAY = isMac ? 'menu bar' : 'tray';
/** The key shortcuts are written with. */
export const MOD_KEY = isMac ? '⌘' : 'Ctrl';
