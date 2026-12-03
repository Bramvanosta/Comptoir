/**
 * The Content-Security-Policy the gallery of the components and the stage of the screens are
 * served under, so that a component or a screen that needs more than the page allows is found by
 * its tests. Stricter than the one of the window of the desktop application
 * (src-tauri/tauri.conf.json), which the web application is built for.
 */
export const POLICY_OF_THE_PAGE = [
  "default-src 'none'",
  "script-src 'self'",
  "style-src 'self'",
  "font-src 'self'",
  "img-src 'self' blob:",
  "connect-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join("; ");
