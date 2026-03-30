#!/bin/sh

trunk build --release
npx workbox-cli injectManifest workbox-config.js
