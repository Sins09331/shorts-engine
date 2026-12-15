(() => {
  "use strict";

  const root = document.getElementById("app");

  function unwrap(envelope) {
    if (envelope && envelope.ok === true) return envelope.data || {};
    if (envelope && envelope.ok === false) {
      console.warn("[engine]", envelope.error);
      return {};
    }
    return envelope || {};
  }

  function readBoot() {
    if (window.__ENGINE_BOOT__) return unwrap(window.__ENGINE_BOOT__);
    if (window.EngineBridge) {
      try {
        return unwrap(JSON.parse(window.EngineBridge.boot()));
      } catch (err) {
        console.warn("[engine] boot failed", err);
      }
    }
    return {};
  }

  function send(cmd, payload) {
    const body = JSON.stringify(payload || {});
    if (window.EngineBridge) {
      try {
        return unwrap(JSON.parse(window.EngineBridge.dispatch(cmd, body)));
      } catch (err) {
        console.warn("[engine] dispatch failed", cmd, err);
        return {};
      }
    }
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd, payload: payload || {} }));
    }
    return {};
  }

  const boot = readBoot();
  const state = {
    feed: boot.feed || { shorts: [], home: [] },
    settings: boot.settings || { appName: "Shorts Engine", mutedByDefault: true },
    tab: "shorts",
    muted: boot.settings ? boot.settings.mutedByDefault !== false : true,
    liked: new Set(),
  };

  const players = new Map();
  let observer = null;

  /* ---------------- helpers ---------------- */

  function escapeHtml(value) {
    return String(value).replace(/[&<>"']/g, (char) => {
      switch (char) {
        case "&":
          return "&amp;";
        case "<":
          return "&lt;";
        case ">":
          return "&gt;";
        case '"':
          return "&quot;";
        default:
          return "&#39;";
      }
    });
  }

  function initials(name) {
    return name
      .replace(/^@/, "")
      .split(/[\s._-]+/)
      .filter(Boolean)
      .slice(0, 2)
      .map((part) => part[0].toUpperCase())
      .join("");
  }

  function formatCount(value) {
    if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1).replace(".", ",")} jt`;
    if (value >= 1_000) return `${(value / 1_000).toFixed(1).replace(".", ",")} rb`;
    return String(value);
  }

  function formatTime(seconds) {
    const total = Math.max(0, Math.round(seconds));
    const minutes = Math.floor(total / 60);
    const rest = total % 60;
    if (minutes >= 60) {
      const hours = Math.floor(minutes / 60);
      return `${hours}:${String(minutes % 60).padStart(2, "0")}:${String(rest).padStart(2, "0")}`;
    }
    return `${minutes}:${String(rest).padStart(2, "0")}`;
  }

  function toast(text) {
    const el = document.createElement("div");
    el.className = "boot";
    el.style.cssText =
      "position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);background:#14141b;border:1px solid var(--line);padding:10px 16px;border-radius:12px;z-index:90";
    el.textContent = text;
    root.appendChild(el);
    setTimeout(() => el.remove(), 1600);
  }

  /* ---------------- media ---------------- */

  function attachMedia(video, clip) {
    const hlsStream = clip.streams.find((stream) => stream.kind === "hls");
    const mp4Stream = clip.streams.find((stream) => stream.kind === "mp4") || clip.streams[0];
    const nativeHls = video.canPlayType("application/vnd.apple.mpegurl") !== "";

    if (hlsStream && !nativeHls && window.Hls && window.Hls.isSupported()) {
      const hls = new window.Hls({
        enableWorker: false,
        capLevelToPlayerSize: true,
        startLevel: -1,
      });
      hls.loadSource(hlsStream.url);
      hls.attachMedia(video);
      video.__hls = hls;
      return "hls.js";
    }

    video.src = (nativeHls && hlsStream ? hlsStream : mp4Stream).url;
    return nativeHls && hlsStream ? "native-hls" : "mp4";
  }

  function releaseMedia(video) {
    if (!video) return;
    if (video.__hls) {
      video.__hls.destroy();
      video.__hls = null;
    }
    video.removeAttribute("src");
    video.load();
  }

  function applyMute() {
    document.querySelectorAll("video").forEach((video) => {
      video.muted = state.muted;
    });
    const toggle = document.querySelector(".icon-btn[data-role='mute']");
    if (toggle) toggle.textContent = state.muted ? "🔇" : "🔊";
  }

  /* ---------------- shorts feed ---------------- */

  function shortsCard(clip) {
    const card = document.createElement("section");
    card.className = "short paused";
    card.dataset.id = clip.id;
    card.innerHTML = `
      <video class="short-video" playsinline loop preload="none" poster="${escapeHtml(clip.poster)}"></video>
      <div class="scrim"></div>
      <div class="short-meta">
        <div class="avatar">${escapeHtml(initials(clip.channel))}</div>
        <div class="text">
          <div class="channel">${escapeHtml(clip.channel)}</div>
          <div class="title">${escapeHtml(clip.title)}</div>
          <div class="stats">${formatCount(clip.stats.views)} tayangan · ${formatTime(clip.durationSecs)}</div>
        </div>
      </div>
      <div class="short-actions">
        <button class="action like" data-role="like">♥<span>${formatCount(clip.stats.likes)}</span></button>
        <button class="action" data-role="comments">💬<span>${formatCount(clip.stats.comments)}</span></button>
        <button class="action" data-role="mute">${state.muted ? "🔇" : "🔊"}</button>
      </div>
      <div class="progress"><div class="bar"></div></div>
      <div class="pause-badge">▶</div>
    `;

    const video = card.querySelector("video");
    video.muted = state.muted;
    let mode = null;
    let lastSent = 0;
    let detail = { positionMs: 0, durationMs: clip.durationSecs * 1000 };

    const ensure = () => {
      if (mode) return;
      mode = attachMedia(video, clip);
    };

    const bar = card.querySelector(".bar");

    video.addEventListener("timeupdate", () => {
      const duration = video.duration || clip.durationSecs;
      detail = {
        positionMs: Math.round(video.currentTime * 1000),
        durationMs: Math.round(duration * 1000),
      };
      if (duration > 0) bar.style.width = `${(video.currentTime / duration) * 100}%`;
      if (detail.positionMs - lastSent > 5000) {
        lastSent = detail.positionMs;
        send("record_progress", { id: clip.id, ...detail });
      }
    });

    video.addEventListener("click", () => {
      if (video.paused) {
        ensure();
        video.play().catch(() => {});
        card.classList.remove("paused");
      } else {
        video.pause();
        card.classList.add("paused");
      }
    });

    card.querySelector(".progress").addEventListener("click", (event) => {
      if (!video.duration) return;
      const rect = event.currentTarget.getBoundingClientRect();
      const ratio = Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width));
      video.currentTime = video.duration * ratio;
    });

    card.querySelector("[data-role='like']").addEventListener("click", (event) => {
      const button = event.currentTarget;
      const liked = state.liked.has(clip.id);
      if (liked) state.liked.delete(clip.id);
      else state.liked.add(clip.id);
      button.classList.toggle("liked", !liked);
      button.querySelector("span").textContent = formatCount(clip.stats.likes + (liked ? 0 : 1));
    });

    card.querySelector("[data-role='mute']").addEventListener("click", (event) => {
      state.muted = !state.muted;
      applyMute();
      event.currentTarget.textContent = state.muted ? "🔇" : "🔊";
    });

    card.querySelector("[data-role='comments']").addEventListener("click", () => {
      toast(`${formatCount(clip.stats.comments)} komentar (demo)`);
    });

    const api = {
      clip,
      video,
      ensure,
      play() {
        ensure();
        card.classList.remove("paused");
        video.play().catch(() => card.classList.add("paused"));
      },
      pause() {
        video.pause();
        card.classList.add("paused");
        if (detail.positionMs > 1000) send("record_progress", { id: clip.id, ...detail });
        lastSent = detail.positionMs;
      },
      stop() {
        video.pause();
        releaseMedia(video);
        mode = null;
        bar.style.width = "0%";
        if (detail.positionMs > 1000) send("record_progress", { id: clip.id, ...detail });
      },
      seek(ms) {
        ensure();
        video.currentTime = ms / 1000;
      },
    };

    players.set(clip.id, api);
    return card;
  }

  function shortsView() {
    const feed = document.createElement("div");
    feed.className = "shorts";
    if (!state.feed.shorts.length) {
      feed.innerHTML =
        '<div class="empty">Feed shorts kosong. Engine belum mengirim klip — lihat <code>engine/src/catalog.rs</code>.</div>';
      return feed;
    }
    state.feed.shorts.forEach((clip) => feed.appendChild(shortsCard(clip)));
    return feed;
  }

  function observeShorts() {
    if (observer) observer.disconnect();
    observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          const id = entry.target.dataset.id;
          const api = players.get(id);
          if (!api) return;
          if (entry.isIntersecting && entry.intersectionRatio >= 0.6) {
            api.play();
          } else if (!entry.isIntersecting) {
            api.stop();
          } else {
            api.pause();
          }
        });
      },
      { threshold: [0, 0.6, 0.95] }
    );
    document.querySelectorAll(".short").forEach((el) => observer.observe(el));
  }

  /* ---------------- home grid ---------------- */

  function homeView() {
    const wrap = document.createElement("div");
    wrap.className = "home";
    wrap.innerHTML = `<h2>${escapeHtml(state.settings.appName || "Shorts Engine")} · beranda</h2>`;

    if (!state.feed.home.length) {
      wrap.innerHTML += '<div class="empty">Belum ada video di beranda.</div>';
      return wrap;
    }

    const grid = document.createElement("div");
    grid.className = "grid";

    state.feed.home.forEach((clip) => {
      const card = document.createElement("article");
      card.className = "card";
      card.innerHTML = `
        <div class="thumb">
          <img loading="lazy" src="${escapeHtml(clip.poster)}" alt="" />
          <span class="duration">${formatTime(clip.durationSecs)}</span>
        </div>
        <div class="card-title">${escapeHtml(clip.title)}</div>
        <div class="card-sub">${escapeHtml(clip.channel)} · ${formatCount(clip.stats.views)} tayangan</div>
      `;
      const img = card.querySelector("img");
      img.addEventListener("error", () => img.remove());
      card.addEventListener("click", () => openDetail(clip));
      grid.appendChild(card);
    });

    wrap.appendChild(grid);
    return wrap;
  }

  function openDetail(clip) {
    document.querySelector(".sheet")?.remove();

    const sheet = document.createElement("div");
    sheet.className = "sheet";
    sheet.innerHTML = `
      <div class="sheet-head">
        <h3>${escapeHtml(clip.title)}</h3>
        <button class="ghost" data-role="close">✕</button>
      </div>
      <video playsinline controls preload="metadata" poster="${escapeHtml(clip.poster)}"></video>
      <div class="sheet-meta">
        <span>${escapeHtml(clip.channel)}</span>
        <span>·</span>
        <span>${formatCount(clip.stats.views)} tayangan</span>
        <span>·</span>
        <span>${formatTime(clip.durationSecs)}</span>
      </div>
      <div class="resume"></div>
    `;

    const video = sheet.querySelector("video");
    attachMedia(video, clip);
    video.muted = state.muted;

    const { positionMs } = send("resume", { id: clip.id }) || {};
    const resumeBox = sheet.querySelector(".resume");

    if (positionMs && positionMs > 2000) {
      const resumeChip = document.createElement("button");
      resumeChip.className = "chip primary";
      resumeChip.textContent = `Lanjut dari ${formatTime(positionMs / 1000)}`;
      resumeChip.addEventListener("click", () => {
        video.currentTime = positionMs / 1000;
        video.play().catch(() => {});
        resumeBox.remove();
      });

      const restartChip = document.createElement("button");
      restartChip.className = "chip";
      restartChip.textContent = "Mulai dari awal";
      restartChip.addEventListener("click", () => {
        video.currentTime = 0;
        video.play().catch(() => {});
        resumeBox.remove();
      });

      resumeBox.append(resumeChip, restartChip);
    } else {
      resumeBox.remove();
    }

    let sent = 0;
    video.addEventListener("timeupdate", () => {
      const ms = Math.round(video.currentTime * 1000);
      if (ms - sent > 5000) {
        sent = ms;
        send("record_progress", {
          id: clip.id,
          positionMs: ms,
          durationMs: Math.round((video.duration || clip.durationSecs) * 1000),
        });
      }
    });

    const close = () => {
      if (video.currentTime > 1) {
        send("record_progress", {
          id: clip.id,
          positionMs: Math.round(video.currentTime * 1000),
          durationMs: Math.round((video.duration || clip.durationSecs) * 1000),
        });
      }
      video.pause();
      releaseMedia(video);
      sheet.remove();
      applyMute();
    };

    sheet.querySelector("[data-role='close']").addEventListener("click", close);
    root.appendChild(sheet);
    applyMute();
  }

  /* ---------------- shell ---------------- */

  function topbar() {
    const bar = document.createElement("header");
    bar.className = "topbar";
    bar.innerHTML = `
      <div class="brand"><span class="dot"></span>${escapeHtml(state.settings.appName || "Shorts Engine")}</div>
      <nav class="tabs">
        <button class="tab ${state.tab === "shorts" ? "active" : ""}" data-tab="shorts">Shorts</button>
        <button class="tab ${state.tab === "home" ? "active" : ""}" data-tab="home">Beranda</button>
      </nav>
      <button class="icon-btn" data-role="mute">${state.muted ? "🔇" : "🔊"}</button>
    `;

    bar.querySelectorAll(".tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        if (state.tab === tab.dataset.tab) return;
        state.tab = tab.dataset.tab;
        players.forEach((api) => api.stop());
        render();
      });
    });

    bar.querySelector("[data-role='mute']").addEventListener("click", () => {
      state.muted = !state.muted;
      applyMute();
    });

    return bar;
  }

  function render() {
    if (observer) observer.disconnect();
    players.forEach((api) => api.stop());
    players.clear();
    root.innerHTML = "";
    root.appendChild(topbar());
    root.appendChild(state.tab === "shorts" ? shortsView() : homeView());
    if (state.tab === "shorts") observeShorts();
    applyMute();
  }

  document.addEventListener("keydown", (event) => {
    if (event.target.matches("input, textarea")) return;
    if (event.key === "m") {
      state.muted = !state.muted;
      applyMute();
    }
    if (event.key === " " && state.tab === "shorts") {
      event.preventDefault();
      const card = document.querySelector(".short:not(.paused)") || document.querySelector(".short");
      card?.querySelector("video")?.click();
    }
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      const container = document.querySelector(".shorts");
      if (!container) return;
      event.preventDefault();
      container.scrollBy({
        top: event.key === "ArrowDown" ? container.clientHeight : -container.clientHeight,
        behavior: "smooth",
      });
    }
    if (event.key === "Escape") document.querySelector(".sheet [data-role='close']")?.click();
  });

  render();
})();
