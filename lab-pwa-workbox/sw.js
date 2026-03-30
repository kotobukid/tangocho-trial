// CDNからWorkboxを読み込む
importScripts('https://storage.googleapis.com/workbox-cdn/releases/7.0.0/workbox-sw.js');

const { precacheAndRoute } = workbox.precaching;
const { registerRoute } = workbox.routing;
const { NetworkFirst } = workbox.strategies;

// Trunk/Workbox CLI がここにリストを注入する
precacheAndRoute(self.__WB_MANIFEST || []);

// API戦略
registerRoute(
    ({ url }) => url.pathname.startsWith('/api/'),
    new NetworkFirst()
);

// SPAナビゲーション
registerRoute(
    ({ request }) => request.mode === 'navigate',
    new NetworkFirst()
);