/* Rupirate storefront service worker (Phase 6d).
   Strategy: network-first for pages (prices/stock must never be stale),
   cache-first for hashed build assets and icons, offline fallback page
   when a navigation fails with no cached copy. API, admin, account,
   cart and checkout requests are never cached. */
const CACHE = 'rupirate-store-v1';
const SHELL = ['/offline.html', '/manifest.webmanifest', '/icons/icon-192.png', '/icons/icon-512.png'];
const NEVER_CACHE = ['/api/', '/admin', '/account', '/cart', '/checkout', '/seller'];

self.addEventListener('install', (event) => {
    event.waitUntil(
        caches
            .open(CACHE)
            .then((cache) => cache.addAll(SHELL))
            .then(() => self.skipWaiting()),
    );
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
            .then(() => self.clients.claim()),
    );
});

self.addEventListener('fetch', (event) => {
    const { request } = event;
    if (request.method !== 'GET') return;
    const url = new URL(request.url);
    if (url.origin !== self.location.origin) return;
    if (NEVER_CACHE.some((prefix) => url.pathname.startsWith(prefix))) return;

    const isAsset =
        url.pathname.startsWith('/build/') || url.pathname.startsWith('/icons/') || url.pathname === '/favicon.ico';
    if (isAsset) {
        event.respondWith(
            caches.match(request).then(
                (cached) =>
                    cached ||
                    fetch(request).then((response) => {
                        const copy = response.clone();
                        caches.open(CACHE).then((cache) => cache.put(request, copy));
                        return response;
                    }),
            ),
        );
        return;
    }

    // Pages and everything else: network first, cache as fallback.
    event.respondWith(
        fetch(request)
            .then((response) => {
                if (response.ok && request.mode === 'navigate') {
                    const copy = response.clone();
                    caches.open(CACHE).then((cache) => cache.put(request, copy));
                }
                return response;
            })
            .catch(async () => {
                const cached = await caches.match(request);
                if (cached) return cached;
                if (request.mode === 'navigate') return caches.match('/offline.html');
                return new Response('', { status: 504, statusText: 'Offline' });
            }),
    );
});
