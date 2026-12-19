// Renders tools/video/promo.html to an MP4, frame by frame.
// Usage (repo root):
//   cargo test video_frames -- --ignored
//   python3 -m http.server 8766 &   # serve the repo root
//   node tools/video/render.js en out.mp4 [fps]
const { chromium } = require("playwright");
const { spawn } = require("child_process");
const [lang = "en", out = `whycrash-${lang}.mp4`, fps = "30"] = process.argv.slice(2);
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
  await page.goto(`http://localhost:8766/tools/video/promo.html?lang=${lang}`);
  const { duration } = await page.evaluate(() => window.ready);
  const n = Math.ceil(duration * fps);
  const ff = spawn("ffmpeg", ["-y", "-loglevel", "error", "-f", "image2pipe", "-framerate", fps, "-i", "-",
    "-c:v", "libx264", "-preset", "slow", "-crf", "18", "-tune", "animation", "-pix_fmt", "yuv420p", "-movflags", "+faststart", out],
    { stdio: ["pipe", "inherit", "inherit"] });
  for (let i = 0; i < n; i++) {
    await page.evaluate((t) => window.seek(t), i / fps);
    const png = await page.screenshot({ type: "png" });
    if (!ff.stdin.write(png)) await new Promise((r) => ff.stdin.once("drain", r));
    if (i % 300 === 0) console.log(`${lang}: frame ${i}/${n}`);
  }
  ff.stdin.end();
  await new Promise((r) => ff.on("close", r));
  await browser.close();
  console.log(`wrote ${out} (${duration.toFixed(1)} s)`);
})();
