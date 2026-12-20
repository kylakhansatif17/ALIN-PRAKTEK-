/* Vector Valley - Portal antar game (Bab 3, 4, 5).
 *
 * Pasang SATU baris ini di dalam <head> index.html tiap game (angka = nomor game):
 *   <script src="portal.js" data-game="1"></script>
 *
 * Skrip ini tidak mengubah kode game. Posisi pemain dibaca dari teks status di layar,
 * lalu penanda portal digambar di atas kanvas setelah game menggambar tiap frame.
 */
(() => {
  'use strict';

  const current = Number(document.currentScript && document.currentScript.dataset.game);
  const TILE = 16;

  // ===== Pengaturan yang boleh kamu ubah =====
  // Letak portal tiap game dalam petak [kolom, baris]. Ubah angkanya bila portal terhalang benda.
  // Cara memilih petak: berdirilah di tempat yang kamu mau, lihat "Posisi: (x, y)" di bar atas
  // (Game 1 dan 2) lalu bagi x dan y dengan 16 dan bulatkan ke bawah. Game 3 langsung menampilkan "Petak (x, y)".
  const PORTAL_TILE = { 1: [13, 1], 2: [21, 7], 3: [40, 12] };
  // true = nama pengguna dan kata sandi dibawa ke game berikutnya agar tidak perlu login ulang.
  // Kata sandi hanya lewat di alamat saat pindah halaman dan langsung dihapus dari alamat.
  const AUTO_LOGIN = false;
  // ============================================
  const HOLD_FRAMES = 30; // berdiri di portal sekitar 0,5 detik untuk masuk

  const GAMES = {
    1: { name: 'Game 1 · Lantai Es dan Angin', port: 3000 },
    2: { name: 'Game 2 · Jembatan Vektor', port: 3001 },
    3: { name: 'Game 3 · Pelataran Menara', port: 43104 },
    4: { name: 'Game 4 · Laboratorium Matriks', port: 43106 },
    5: { name: 'Game 5 · Puncak Menara', port: 43108 },
  };

  // Lokasi portal keluar di tiap game (petak), dan game tujuannya.
  // kind "pixel": posisi pemain dalam piksel (Game 1 dan 2). kind "tile": petak (Game 3).
  const PORTALS = {
    1: { next: 2, tx: PORTAL_TILE[1][0], ty: PORTAL_TILE[1][1], kind: 'pixel', mapW: 240, mapH: 160 },
    2: { next: 3, tx: PORTAL_TILE[2][0], ty: PORTAL_TILE[2][1], kind: 'pixel', mapW: 384, mapH: 256 },
    3: { next: 4, tx: PORTAL_TILE[3][0], ty: PORTAL_TILE[3][1], kind: 'tile' },
  };

  const portal = PORTALS[current];
  if (!portal) return;

  const VIEW_W = 240;
  const VIEW_H = 160;
  let held = 0;
  let armed = false; // portal baru aktif setelah pemain pernah berada di luar lingkarannya
  let leaving = false;
  let lastStamp = -1;
  let banner = null;

  const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), Math.max(lo, hi));

  function usernameInput() {
    return document.querySelector('input[autocomplete="username"]');
  }

  // Menyimpan akun yang barusan dipakai login (hanya di memori halaman ini).
  let lastLogin = null;
  document.addEventListener('submit', (event) => {
    const form = event.target;
    if (!form || !form.querySelector) return;
    const pass = form.querySelector('input[type="password"]');
    const user = form.querySelector('input[autocomplete="username"]');
    if (pass && user && pass.value) lastLogin = { user: user.value.trim(), pass: pass.value };
  }, true);

  function encodeText(text) {
    return btoa(String.fromCharCode(...new TextEncoder().encode(text)));
  }

  function decodeText(text) {
    return new TextDecoder().decode(Uint8Array.from(atob(text), (c) => c.charCodeAt(0)));
  }

  function targetUrl(game) {
    const name = (lastLogin && lastLogin.user) || (usernameInput() && usernameInput().value.trim()) || '';
    const query = name ? `?u=${encodeURIComponent(name)}` : '';
    const hash = AUTO_LOGIN && lastLogin ? `#p=${encodeURIComponent(encodeText(lastLogin.pass))}` : '';
    return `${location.protocol}//${location.hostname}:${GAMES[game].port}/${query}${hash}`;
  }

  // Membaca posisi pemain dari teks status. Mengembalikan null bila belum bermain.
  function readPlayer() {
    if (portal.kind === 'pixel') {
      const status = document.getElementById('status');
      const m = status && /Posisi: \(([-\d.]+), ([-\d.]+)\)/.exec(status.textContent);
      if (!m) return null;
      const x = Math.floor(parseFloat(m[1]));
      const y = Math.floor(parseFloat(m[2]));
      const camX = portal.mapW > VIEW_W ? clamp(x + 8 - VIEW_W / 2, 0, portal.mapW - VIEW_W) : 0;
      const camY = portal.mapH > VIEW_H ? clamp(y + 8 - VIEW_H / 2, 0, portal.mapH - VIEW_H) : 0;
      const dx = x + 8 - (portal.tx * TILE + TILE / 2);
      const dy = y + 8 - (portal.ty * TILE + TILE / 2);
      return { camX, camY, inside: Math.abs(dx) < 10 && Math.abs(dy) < 10 };
    }
    const debug = document.getElementById('debug-status');
    const m = debug && /Petak \((\d+), (\d+)\) · Kamera \((\d+), (\d+)\) px · Mode (\S+)/.exec(debug.textContent);
    if (!m || m[5] !== 'Eksplorasi') return null;
    return { camX: Number(m[3]), camY: Number(m[4]), inside: Number(m[1]) === portal.tx && Number(m[2]) === portal.ty };
  }

  function drawMarker(ctx, camX, camY, time) {
    const sx = portal.tx * TILE - camX;
    const sy = portal.ty * TILE - camY;
    if (sx < -TILE || sy < -TILE || sx > VIEW_W || sy > VIEW_H) return;
    const t = time / 1000;
    ctx.save();
    ctx.imageSmoothingEnabled = false;
    const cx = sx + TILE / 2;
    const cy = sy + TILE / 2;
    ctx.fillStyle = `rgba(122, 162, 247, ${0.25 + 0.1 * Math.sin(t * 4)})`;
    ctx.beginPath();
    ctx.arc(cx, cy, 9, 0, Math.PI * 2);
    ctx.fill();
    for (let i = 0; i < 8; i++) {
      const a = t * 3 + (i * Math.PI) / 4;
      const r = 6.5;
      ctx.fillStyle = i % 2 ? '#bb9af7' : '#7dcfff';
      ctx.fillRect(Math.round(cx + Math.cos(a) * r) - 1, Math.round(cy + Math.sin(a) * r) - 1, 2, 2);
    }
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(Math.round(cx) - 1, Math.round(cy) - 1, 2, 2);
    ctx.font = 'bold 6px monospace';
    ctx.textAlign = 'center';
    ctx.fillStyle = '#1a1b26';
    ctx.fillText(`G${portal.next}`, cx + 0.5, sy - 1.5);
    ctx.fillStyle = '#e0af68';
    ctx.fillText(`G${portal.next}`, cx, sy - 2);
    ctx.restore();
  }

  function showBanner(text) {
    if (!banner) {
      banner = document.createElement('div');
      banner.setAttribute('role', 'status');
      banner.style.cssText = 'position:fixed;left:50%;top:12px;transform:translateX(-50%);z-index:50;' +
        'background:#1a1b26f5;color:#fff;border:1px solid #7aa2f7;border-radius:6px;padding:8px 14px;' +
        'font:13px monospace;pointer-events:none;';
      document.body.appendChild(banner);
    }
    banner.textContent = text;
    banner.hidden = !text;
  }

  function enterPortal() {
    if (leaving) return;
    leaving = true;
    showBanner(`Memasuki portal menuju ${GAMES[portal.next].name}...`);
    const save = document.getElementById('btn-save');
    const canSave = Boolean(save && !save.disabled);
    if (canSave) save.click(); // simpan progres dulu (Game 1 dan 2)
    setTimeout(() => { location.href = targetUrl(portal.next); }, canSave ? 800 : 300);
  }

  function tick(time) {
    const canvas = document.getElementById('gba') || document.getElementById('field');
    const player = readPlayer();
    if (!canvas || !player) { held = 0; armed = false; return; }
    drawMarker(canvas.getContext('2d'), player.camX, player.camY, time);
    if (time === lastStamp) return; // Game 3 memanggil loop dua kali per frame
    lastStamp = time;
    if (leaving) return;
    if (!player.inside) armed = true;
    if (player.inside && armed) {
      held += 1;
      showBanner(`Portal ke ${GAMES[portal.next].name}: tahan posisi (${Math.min(held, HOLD_FRAMES)}/${HOLD_FRAMES})`);
      if (held >= HOLD_FRAMES) enterPortal();
    } else {
      held = 0;
      showBanner(player.inside ? 'Melangkahlah keluar lalu masuk lagi ke portal.' : '');
    }
  }

  // Jalankan tick() setelah setiap callback requestAnimationFrame milik game.
  const nativeRaf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (callback) => nativeRaf((time) => {
    try { callback(time); } finally { tick(time); }
  });

  function buildLinks() {
    const bar = document.createElement('nav');
    bar.setAttribute('aria-label', 'Pindah game');
    bar.style.cssText = 'position:fixed;right:6px;bottom:6px;z-index:40;display:flex;gap:6px;' +
      'font:11px monospace;background:#1a1b26cc;border:1px solid #414868;border-radius:6px;padding:4px 8px;';
    for (const id of [1, 2, 3, 4, 5]) {
      const item = document.createElement(id === current ? 'span' : 'a');
      item.textContent = `G${id}`;
      item.title = GAMES[id].name;
      if (id === current) {
        item.style.color = '#e0af68';
      } else {
        item.href = targetUrl(id);
        item.style.color = '#7aa2f7';
        item.addEventListener('click', (event) => { event.preventDefault(); location.href = targetUrl(id); });
      }
      bar.appendChild(item);
    }
    document.body.appendChild(bar);
  }

  // Mengisi login dari alamat (?u=nama#p=sandi) lalu masuk otomatis bila sandi ikut terbawa.
  function prefillLogin() {
    let pass = null;
    const match = /^#p=(.+)$/.exec(location.hash);
    if (match) {
      try { pass = decodeText(decodeURIComponent(match[1])); } catch (error) { pass = null; }
      history.replaceState(null, '', location.pathname + location.search); // hapus sandi dari alamat
    }
    const name = new URLSearchParams(location.search).get('u');
    const input = usernameInput();
    const password = document.querySelector('input[type="password"]');
    if (!name || !input || !password) return;
    input.value = name;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    if (AUTO_LOGIN && pass) {
      password.value = pass;
      password.dispatchEvent(new Event('input', { bubbles: true }));
      if (password.form && password.form.requestSubmit) password.form.requestSubmit();
    } else {
      password.focus();
    }
  }

  document.addEventListener('DOMContentLoaded', () => { buildLinks(); prefillLogin(); });
})();
