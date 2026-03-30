// CDNからWorkboxを読み込む
importScripts('https://storage.googleapis.com/workbox-cdn/releases/7.0.0/workbox-sw.js');

const { precacheAndRoute } = workbox.precaching;
const { registerRoute } = workbox.routing;
const { NetworkFirst, StaleWhileRevalidate } = workbox.strategies;

// Trunk/Workbox CLI がここにリストを注入する
precacheAndRoute(self.__WB_MANIFEST || []);

// API戦略 (jsonplaceholder)
registerRoute(
    ({ url }) => url.hostname === 'jsonplaceholder.typicode.com',
    new StaleWhileRevalidate({
        cacheName: 'api-cache',
        plugins: [
            {
                cacheWillUpdate: async ({response}) => {
                    console.log('Cache will update with response status:', response.status);
                    return response;
                },
                cachedResponseWillBeUsed: async ({cachedResponse}) => {
                    if (cachedResponse) {
                        console.log('Using cached response with status:', cachedResponse.status);
                    }
                    return cachedResponse;
                }
            }
        ]
    })
);

// API戦略 (ローカルAPI用)
registerRoute(
    ({ url }) => url.pathname.startsWith('/api/'),
    new NetworkFirst()
);

// SPAナビゲーション
registerRoute(
    ({ request }) => request.mode === 'navigate',
    new NetworkFirst()
);