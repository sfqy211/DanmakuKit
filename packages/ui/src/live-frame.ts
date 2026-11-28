/**
 * 从直播流里抓取「此刻」的一帧。
 *
 * 这是平台无关的浏览器实现：调用方提供可播放 FLV 的地址和一个
 * mpegts.js 兼容播放器（桌面端直接传 `mpegts`，网页端传自己的实例），
 * 函数内部用隐藏的 `<video>` 解码、canvas 截帧，最后返回纯 base64 JPEG。
 *
 * 不在包里硬依赖 mpegts.js，避免桌面端与网页端被迫使用同一份播放器版本。
 */

/** mpegts.js 播放器的最小结构；真实实例直接结构兼容。 */
export interface MpegtsPlayerLike {
  on(event: string, listener: (...args: unknown[]) => void): void;
  attachMediaElement(element: HTMLMediaElement): void;
  load(): void;
  play(): Promise<void>;
  pause(): void;
  unload(): void;
  detachMediaElement(): void;
  destroy(): void;
}

/** mpegts.js 命名空间的最小结构。 */
export interface MpegtsLike {
  isSupported(): boolean;
  createPlayer(
    source: { type: "flv"; isLive: boolean; url: string },
    config?: Record<string, unknown>
  ): MpegtsPlayerLike;
  Events: {
    ERROR: string;
    LOADING_COMPLETE: string;
  };
}

export interface CaptureLiveFrameOptions {
  /** 可被浏览器 fetch 的 FLV 地址（桌面端通常是本地代理 URL） */
  streamUrl: string;
  /** 播放器实现，桌面端传 mpegts.js 的默认导出 */
  mpegts: MpegtsLike;
  /** 输出最长边，默认 1280，限制在 320–1920；不会放大源画面 */
  maxWidth?: number;
  /** 整体超时，默认 12 秒 */
  timeoutMs?: number;
  /** JPEG 质量，默认 0.85 */
  quality?: number;
}

export interface CapturedLiveFrame {
  /** 纯 base64（不含 `data:image/jpeg;base64,` 前缀） */
  imageBase64: string;
  width: number;
  height: number;
}

const DEFAULT_MAX_WIDTH = 1280;
const DEFAULT_TIMEOUT_MS = 12_000;
const MIN_MAX_WIDTH = 320;
const MAX_MAX_WIDTH = 1920;

/** 抓取一帧；失败时抛错，由调用方决定是否降级到房间关键帧。 */
export async function captureLiveFrame(
  options: CaptureLiveFrameOptions
): Promise<CapturedLiveFrame> {
  if (typeof document === "undefined" || !document.body) {
    throw new Error("抓帧只能在浏览器环境运行");
  }
  if (!options.mpegts.isSupported()) {
    throw new Error("当前浏览器不支持 MSE，无法抓取直播画面");
  }

  const timeoutMs = clamp(options.timeoutMs ?? DEFAULT_TIMEOUT_MS, 1000, 30_000);
  const maxWidth = clamp(options.maxWidth ?? DEFAULT_MAX_WIDTH, MIN_MAX_WIDTH, MAX_MAX_WIDTH);
  const quality = clamp(options.quality ?? 0.85, 0.4, 0.95);

  const video = document.createElement("video");
  video.muted = true;
  video.autoplay = true;
  video.playsInline = true;
  video.setAttribute("aria-hidden", "true");
  // 不用 display:none：部分 Chromium 版本会因此停止解码；
  // 放到视口外并保持极小尺寸，既不解码影响布局，也不干扰用户。
  video.style.cssText =
    "position:fixed;left:-10000px;top:0;width:2px;height:2px;opacity:0.01;pointer-events:none;";
  document.body.appendChild(video);

  let player: MpegtsPlayerLike;
  try {
    player = options.mpegts.createPlayer(
      { type: "flv", isLive: true, url: options.streamUrl },
      {
        enableStashBuffer: false,
        stashInitialSize: 128,
        autoCleanupSourceBuffer: true
      }
    );
  } catch (error) {
    video.remove();
    throw error;
  }

  let playerError: string | null = null;
  let upstreamEnded = false;
  let settled = false;

  player.on(options.mpegts.Events.ERROR, (...args: unknown[]) => {
    const detail = args.map((value) => String(value)).join(" ");
    playerError = detail || "直播流播放器报错";
  });
  player.on(options.mpegts.Events.LOADING_COMPLETE, () => {
    upstreamEnded = true;
  });

  const cleanup = () => {
    if (settled) return;
    settled = true;
    try {
      player.pause();
      player.unload();
      player.detachMediaElement();
      player.destroy();
    } catch {
      // 播放器可能已处于异常状态，清理失败不影响结果
    }
    try {
      video.pause();
      video.removeAttribute("src");
      video.load();
      video.remove();
    } catch {
      // 元素可能已被页面卸载
    }
  };

  try {
    player.attachMediaElement(video);
    player.load();
    // 静音自动播放通常被允许；即使 play() 被拒绝，也先等解码器出帧。
    void player.play().catch(() => undefined);

    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      if (playerError) {
        throw new Error(`直播流播放失败：${playerError}`);
      }
      if (video.videoWidth > 0 && video.readyState >= 2) {
        break;
      }
      await sleep(80);
    }

    if (!(video.videoWidth > 0 && video.readyState >= 2)) {
      throw new Error(upstreamEnded ? "直播流提前结束，未拿到画面" : "等待直播画面超时");
    }

    // 等一帧真正呈现：rVFC 可用时优先，否则给解码器一点时间。
    await waitForPresentedFrame(video, 600);

    const sourceWidth = video.videoWidth;
    const sourceHeight = video.videoHeight;
    if (!sourceWidth || !sourceHeight) {
      throw new Error("直播画面尺寸无效");
    }
    const scale = Math.min(1, maxWidth / sourceWidth);
    const width = Math.max(1, Math.round(sourceWidth * scale));
    const height = Math.max(1, Math.round(sourceHeight * scale));

    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d");
    if (!context) {
      throw new Error("无法创建 canvas 上下文");
    }
    context.drawImage(video, 0, 0, width, height);

    const dataUrl = canvas.toDataURL("image/jpeg", quality);
    const comma = dataUrl.indexOf(",");
    if (comma < 0) {
      throw new Error("画面编码失败");
    }
    return {
      imageBase64: dataUrl.slice(comma + 1),
      width,
      height
    };
  } finally {
    cleanup();
  }
}

type VideoWithFrameCallback = HTMLVideoElement & {
  requestVideoFrameCallback?: (callback: () => void) => number;
};

function waitForPresentedFrame(video: HTMLVideoElement, timeoutMs: number): Promise<void> {
  return new Promise((resolve) => {
    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      resolve();
    };
    const element = video as VideoWithFrameCallback;
    if (typeof element.requestVideoFrameCallback === "function") {
      element.requestVideoFrameCallback(() => finish());
    }
    setTimeout(finish, timeoutMs);
  });
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}
