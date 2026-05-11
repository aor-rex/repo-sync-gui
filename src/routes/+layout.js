export const prerender = true;

export function load({ url }) {
  const path = url.pathname.slice(1) || 'dashboard';
  return { section: path };
}
