module.exports = {
  globDirectory: "dist/",
  globPatterns: [
    "**/*.{wasm,js,css,html,json,png,svg}"
  ],
  swDest: "dist/sw.js",
  swSrc: "sw.js"
};
