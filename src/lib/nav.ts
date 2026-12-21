/**
 * SPA navigation helper: updates the URL without a full page reload and
 * notifies both the layout (sidebar highlight) and the app router.
 */
export function navigate(href: string): void {
  const current = window.location.pathname + window.location.search;
  if (current === href) return;
  window.history.pushState({}, '', href);
  window.dispatchEvent(new Event('routechange'));
}
