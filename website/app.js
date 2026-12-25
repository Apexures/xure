(() => {
  'use strict';

  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));

  // ---------- 1. Bilingual ID / EN Dictionary ----------
  const I18N = {
    id: {
      nav_tour: 'Pratinjau', nav_features: 'Fitur', nav_gallery: 'Galeri', nav_hotkeys: 'Pintasan', nav_privacy: 'Privasi', nav_get: 'Unduh Xure',
      hero_kick: '7 siluet · 10 tema (+Auto) · 4 skin pemutar',
      hero_h1_a: 'Notch hidup', hero_h1_b: 'di tepi layar.',
      hero_lede: 'Mata yang menyatu di kaca notch, musik berkaset & Holo CD, lirik dua bahasa, mixer ambient 8-kanal, dan alat layar harian dalam satu kapsul ringan.',
      dl_rel_sub: 'Rilis perdana · Windows 10/11', dl_rel_main: 'Unduh Xure', badge_free: 'Gratis',
      dl_src_sub: 'Kode sumber Rust', dl_src_main: 'Bangun sendiri',
      hero_explore: 'Lihat Xure beraksi ›', hero_meta: 'Tanpa login, tanpa kunci API, lisensi MIT, dan nol telemetri.',
      tab_media: 'Media', tab_widgets: 'Widget', tab_focus: 'Fokus', tab_tray: 'Rak', tab_quick: 'Cepat', tab_lyrics: 'Lirik Live',
      float_lbl: 'Melayang', dual_lbl: 'Dua Bahasa', lyr_hint: 'Klik baris lirik untuk seek',
      w_prayer: 'Waktu Sholat', w_tasks: 'Aktivitas live',
      st_notch: 'Notch', st_island: 'Island', st_edge: 'Tepi Laser', st_stealth: 'Garis Tipis', st_cassette: 'Kaset',
      sp_calm: 'Tenang', sp_bal: 'Seimbang', sp_snap: 'Sigap', sp_bounce: 'Membal',
      cap_0: '<b>Living Notch menyatu,</b> jembatan metaball gooey, 7 siluet, &amp; 10 tema (+Auto OS) termasuk CRT Green dan Nothing.',
      cap_1: '<b>4 skin &amp; 5 visualizer,</b> ganti Cover, Vinyl, Cassette Deck, atau Holo CD lengkap waveform scrubber.',
      cap_2: '<b>Lirik dua bahasa,</b> baris terjemahan cached, word-pop karaoke, dan mode Lirik Melayang.',
      cap_3: '<b>Widget lengkap,</b> kurva cuaca 6 jam, waktu sholat, hidrasi, dan baterai TWS.',
      cap_4: '<b>Fokus &amp; aktivitas live,</b> Pomodoro, 8-kanal ambient synth, eye-break 20-20-20, dan teleprompter.',
      cap_5: '<b>Bilah Cepat.</b> Coba &gt;crt, &gt;dotmatrix, &gt;paper, &gt;nothing, &gt;win, atau &gt;profile cinematic.',
      feat_kick: 'Fitur terbaru', feat_h2: 'Semuanya dalam satu tatapan.',
      feat_lede: 'Maskot menyatu dengan topi Tamagotchi & Bongo Cat, musik interaktif, synth audio murni, dan alat produktivitas tanpa beban.',
      tag_bot: 'Living Notch v3 · Maskot Menyatu',
      c_bot_h: 'Wajah hidup di kaca notch — plus topi & Bongo Cat',
      c_bot_p: 'Tanpa bola terpisah — aura bernapas dan sepasang mata bercahaya menyatu langsung di kaca notch. Sekarang dilengkapi 6 topi Tamagotchi, reaksi ketikan Bongo Cat tanpa keylogging, mulut lapar Drag-to-Feed, dan sinkron langsung ke logo navbar.',
      bot_hint: 'Klik untuk mengelus · goyang kursor cepat',
      bot_aura: 'Aura internal (ikut ubah logo navbar)',
      bot_eye: 'Gaya mata & ekspresi', bot_pet: 'Elus ^ ^',
      bot_hat_lbl: 'Topi Tamagotchi', hat_none: 'Polos',
      bot_bongo_lbl: 'Reaksi Bongo Cat & Drag-to-Feed', bongo_tap: 'Ketuk!', feed_btn: 'Drag-to-Feed',
      c_lyr_h: 'Skin pemutar, visualizer & lirik dua bahasa',
      c_lyr_p: 'Ganti 5 mode visualizer live, lihat terjemahan lirik otomatis di bawah baris karaoke, sinkron MV 1 klik, atau lepaskan Lirik Melayang.',
      tag_audio: '8-kanal synth prosedural offline',
      c_amb_h: 'Mixer suara ambient 8-kanal',
      c_amb_p: 'Racik suasana kerja dari Hujan, Brown/Pink Noise, Ombak, Api, Angin, Jangkrik, hingga Vinyl crackle — disintesis langsung tanpa satu file MP3 pun.',
      amb_idle: 'Siap · geser fader untuk mulai', amb_stop: 'Senyap',
      amb_rain: 'Hujan', amb_ocean: 'Ombak', amb_fire: 'Api', amb_wind: 'Angin', amb_crickets: 'Jangkrik',
      amb_pfoc: 'Preset Fokus', amb_pcamp: 'Malam Api Unggun', amb_pcafe: 'Lo-Fi Vinyl',
      c_wid_h: 'Cuaca 6 jam, sholat & hidrasi',
      c_wid_p: 'Kurva suhu 6 jam, jadwal sholat offline lintas metode, fase bulan, pelacak minum harian dengan ledakan partikel, dan baterai TWS.',
      tag_live: 'Fokus & Aktivitas Live',
      c_foc_h: 'Pomodoro, USB HUD, AI & Teleprompter',
      c_foc_p: 'Timer Pomodoro, pengingat istirahat mata 20-20-20, status AI Coding Agent, deteksi USB colok-cabut, Download Watcher, dan Teleprompter di tepi kamera.',
      pomo_start: 'Mulai', pomo_pause: 'Jeda', pomo_reset: 'Ulang',
      c_qck_h: 'Bilah Cepat, 6 profil & Boss-Key',
      c_qck_p: 'Kalkulator offline, pencari jendela (>win), ganti tema/siluet instan, 6 profil bawaan, dan Boss-Key (Ctrl+Alt+H) untuk menyamarkan info sensitif seketika.',
      q_calc_hint: 'Kalkulator offline',
      c_tray_h: 'Rak file, batch ZIP, SHA-256 & QR',
      c_tray_p: 'Parkir file lintas jendela, konversi JPG/PNG, arsip ZIP 1 klik, cek integritas SHA-256 (#) langsung di browser ini, dan QR offline.',
      tray_ready: 'Siap diseret, ZIP, atau hitung SHA-256',
      tag_mech: 'Synth switch + Keystroke OSD',
      c_mech_h: 'Keyboard mekanik & OSD tombol',
      c_mech_p: 'Coba 4 profil suara switch mekanik prosedural (Thocky, Creamy, Typewriter, Soft) langsung di Web Audio sambil melihat HUD tombol mengambang.',
      mech_hint: 'Hanya hitung ketukan untuk Bongo Cat — nol perekaman isi teks.',
      tag_ctrl: 'Pusat Kontrol', c_mix_h: 'Mixer aplikasi & redup ekstra',
      c_mix_p: 'Atur volume tiap aplikasi langsung di notch, ganti output audio 1 klik, aktifkan Redup Ekstra malam hari, dan ubah Mode Daya.',
      ctrl_dim: 'Redup Ekstra', ctrl_pwr: 'Seimbang',
      c_ergo_h: 'Ramah tab, lup warna WCAG & harmoni palet',
      c_ergo_p: 'Tahan Alt atau klik kanan untuk tembus klik langsung ke tab browser, strip auto-hide 5px, Pin tangkapan layar mengambang, OCR offline, plus lup warna 11×11 dengan cek kontras WCAG AA/AAA dan generator warna harmonis.',
      ergo_ghost: 'Simulasi Tembus Alt', ergo_strip: 'Mode Strip 5px', ergo_shake: 'Shake-to-Summon',
      loupe_hint: 'Klik swatch untuk ganti warna',
      gal_kick: 'Tangkapan asli', gal_h2: 'Langsung dari aplikasi Xure.',
      gal_lede: 'Semua tampilan di bawah adalah hasil render native aplikasi — klik gambar mana pun untuk melihat lebih dekat.',
      gf_all: 'Semua (13)', gf_media: 'Media & Skin', gf_theme: 'Tema & Siluet', gf_tools: 'Alat & Pengaturan',
      lb_close: 'Tutup',
      hk_kick: 'Pintasan', hk_h2: 'Enam pintasan dari mana saja.',
      hk_1: 'Buka atau tutup Xure Notch',
      hk_2: 'Bilah Cepat, kalkulator, jendela >win, perintah tema',
      hk_3: 'Jalankan Smart Offline OCR',
      hk_4: 'Snip instan (tekan P untuk Pin mengambang)',
      hk_5: 'Lup warna WCAG & Harmoni (5 format)',
      hk_6: 'Boss-Key: samarkan info sensitif seketika',
      priv_kick: 'Privasi & performa', priv_h2: 'Milik Anda, tetap di perangkat Anda.',
      p1_h: 'Lokal sepenuhnya', p1_p: 'Pengaturan, tugas, catatan, riwayat warna, dan berkas tersimpan lokal di perangkat Anda. Bongo Cat hanya menghitung ketukan — tidak pernah membaca isi ketikan.',
      p2_h: 'Gratis tanpa akun', p2_p: '100% gratis berlisensi MIT tanpa langganan, tanpa kunci API berbayar, tanpa iklan, dan tanpa telemetri/analitik.',
      p3_h: 'Ringan dengan Rust', p3_p: 'Dibangun secara native tanpa Electron atau WebView2. Animasi mulus hingga 165 Hz dan tidur di ~0% CPU saat diam.',
      dl_h2: 'Mulai pakai Xure.', dl_lede: 'Rilis perdana tersedia untuk Windows 10 dan 11. Langsung jalankan, atau bangun sendiri dari kode sumber Rust.',
      dl_doc: 'Dokumentasi', dl_copy: 'Salin', dl_copied: 'Tersalin',
      ft_left: '© 2026 Xure · Lisensi MIT · Lirik YouTube Music & LRCLIB · Cuaca MET Norway',
    },
    en: {
      nav_tour: 'Preview', nav_features: 'Features', nav_gallery: 'Gallery', nav_hotkeys: 'Shortcuts', nav_privacy: 'Privacy', nav_get: 'Get Xure',
      hero_kick: '7 silhouettes · 10 themes (+Auto) · 4 player skins',
      hero_h1_a: 'A living notch', hero_h1_b: 'on your screen edge.',
      hero_lede: 'Eyes fused straight into the notch glass, cassette & Holo CD music skins, dual-language lyrics, an 8-channel ambient mixer, and daily tools in one light capsule.',
      dl_rel_sub: 'First release · Windows 10/11', dl_rel_main: 'Download Xure', badge_free: 'Free',
      dl_src_sub: 'Rust source code', dl_src_main: 'Build from source',
      hero_explore: 'See Xure in action ›', hero_meta: 'No sign-in, no API keys, MIT license, and zero telemetry.',
      tab_media: 'Media', tab_widgets: 'Widgets', tab_focus: 'Focus', tab_tray: 'Shelf', tab_quick: 'Quick', tab_lyrics: 'Live Lyrics',
      float_lbl: 'Float', dual_lbl: 'Dual-Lang', lyr_hint: 'Click any line to seek track',
      w_prayer: 'Prayer Times', w_tasks: 'Live activities',
      st_notch: 'Notch', st_island: 'Island', st_edge: 'Laser Edge', st_stealth: 'Stealth', st_cassette: 'Cassette',
      sp_calm: 'Calm', sp_bal: 'Balanced', sp_snap: 'Snappy', sp_bounce: 'Bouncy',
      cap_0: '<b>Fused Living Notch,</b> gooey metaball bridge, 7 silhouettes, &amp; 10 themes (+Auto OS) including CRT Green and Nothing.',
      cap_1: '<b>4 skins &amp; 5 visualizers,</b> switch Cover, Vinyl, Cassette Deck, or Holo CD with a live waveform scrubber.',
      cap_2: '<b>Dual-language lyrics,</b> cached translation sub-line, karaoke word-pop, and Float Lyrics mode.',
      cap_3: '<b>Daily widgets,</b> 6-hour temperature curve, prayer times, hydration tracker, and TWS battery.',
      cap_4: '<b>Focus &amp; live activities,</b> Pomodoro, 8-ch ambient synth, 20-20-20 eye-break, and teleprompter.',
      cap_5: '<b>Quick Bar.</b> Try &gt;crt, &gt;dotmatrix, &gt;paper, &gt;nothing, &gt;win, or &gt;profile cinematic.',
      feat_kick: 'Latest features', feat_h2: 'Everything at a single glance.',
      feat_lede: 'A fused mascot with Tamagotchi hats & Bongo Cat pulses, interactive audio skins, pure synth audio, and featherweight utilities.',
      tag_bot: 'Living Notch v3 · Fused Mascot',
      c_bot_h: 'A living face inside the notch — with hats & Bongo Cat',
      c_bot_p: 'No detached floating orb — breathing internal aura and glowing eyes live straight inside the notch glass. Now with 6 Tamagotchi hats, zero-keylog Bongo Cat typing pulse, Drag-to-Feed hungry mouth, and live navbar logo sync.',
      bot_hint: 'Click to pet · shake cursor fast',
      bot_aura: 'Internal aura (syncs navbar logo)',
      bot_eye: 'Eye style & mood', bot_pet: 'Pet ^ ^',
      bot_hat_lbl: 'Tamagotchi hats', hat_none: 'None',
      bot_bongo_lbl: 'Bongo Cat pulse & Drag-to-Feed', bongo_tap: 'Tap!', feed_btn: 'Drag-to-Feed',
      c_lyr_h: 'Player skins, visualizers & dual-language lyrics',
      c_lyr_p: 'Switch 5 live visualizer modes, read cached translated lyrics beneath karaoke lines, sync MVs in one click, or pop out Floating Lyrics.',
      tag_audio: '8-ch offline procedural synth',
      c_amb_h: '8-channel ambient sound mixer',
      c_amb_p: 'Blend Rain, Brown/Pink Noise, Ocean, Fire, Wind, Crickets, and Vinyl crackle — synthesized live in memory with zero MP3 files.',
      amb_idle: 'Ready · slide any fader to start', amb_stop: 'Mute all',
      amb_rain: 'Rain', amb_ocean: 'Ocean', amb_fire: 'Fire', amb_wind: 'Wind', amb_crickets: 'Crickets',
      amb_pfoc: 'Focus preset', amb_pcamp: 'Campfire night', amb_pcafe: 'Lo-Fi Vinyl',
      c_wid_h: '6-hour weather, prayer & hydration',
      c_wid_p: 'Smooth 6-hour temperature curve, offline prayer times across methods, moon phase, particle-burst hydration tracker, and TWS battery.',
      tag_live: 'Focus & Live Activities',
      c_foc_h: 'Pomodoro, USB HUD, AI & Teleprompter',
      c_foc_p: 'Pomodoro timer, 20-20-20 eye-break reminders, AI Coding Agent status, USB plug-in HUD, Download Watcher, and edge Teleprompter.',
      pomo_start: 'Start', pomo_pause: 'Pause', pomo_reset: 'Reset',
      c_qck_h: 'Quick Bar, 6 profiles & Boss-Key',
      c_qck_p: 'Offline calculator, window switcher (>win), instant theme/silhouette commands, 6 built-in profiles, and Boss-Key (Ctrl+Alt+H) privacy mask.',
      q_calc_hint: 'Offline calculator',
      c_tray_h: 'File shelf, batch ZIP, SHA-256 & QR',
      c_tray_p: 'Park files across windows, convert JPG/PNG, batch ZIP in one click, verify SHA-256 (#) right here in your browser, and offline QR.',
      tray_ready: 'Ready to drag, ZIP, or hash SHA-256',
      tag_mech: 'Switch synth + Keystroke OSD',
      c_mech_h: 'Mechanical switch synth & key OSD',
      c_mech_p: 'Audition 4 procedural mechanical switch profiles (Thocky, Creamy, Typewriter, Soft) via Web Audio with the floating keystroke HUD.',
      mech_hint: 'Counts taps only for Bongo Cat — never logs what you type.',
      tag_ctrl: 'Control Center', c_mix_h: 'Per-app mixer & extra dimmer',
      c_mix_p: 'Adjust individual app volumes inside the notch, switch audio outputs in one click, enable late-night Extra Dimmer, and swap power plans.',
      ctrl_dim: 'Extra Dimmer', ctrl_pwr: 'Balanced',
      c_ergo_h: 'Tab-friendly, WCAG loupe & palette harmony',
      c_ergo_p: 'Hold Alt or right-click to click straight through to browser tabs, 5px auto-hide strip, floating Pin Snip, offline OCR, plus an 11×11 color loupe with WCAG AA/AAA contrast and harmony swatches.',
      ergo_ghost: 'Ghost Alt Sim', ergo_strip: '5px Strip Mode', ergo_shake: 'Shake-to-Summon',
      loupe_hint: 'Click swatch to cycle color',
      gal_kick: 'Real captures', gal_h2: 'Straight from the Xure app.',
      gal_lede: 'Every frame below is a real native capture of the app — click any shot to inspect it closely.',
      gf_all: 'All (13)', gf_media: 'Media & Skins', gf_theme: 'Themes & Shapes', gf_tools: 'Tools & Settings',
      lb_close: 'Close',
      hk_kick: 'Shortcuts', hk_h2: 'Six shortcuts from anywhere.',
      hk_1: 'Toggle Xure Notch open or closed',
      hk_2: 'Quick Bar, calculator, >win switcher, theme commands',
      hk_3: 'Run Smart Offline OCR',
      hk_4: 'Instant snip (press P to Pin on screen)',
      hk_5: 'WCAG & Harmony color loupe (5 formats)',
      hk_6: 'Boss-Key: blur sensitive content instantly',
      priv_kick: 'Privacy & performance', priv_h2: 'Yours, staying on your device.',
      p1_h: 'Local by default', p1_p: 'Settings, tasks, notes, color history, and shelved files stay local on your machine. Bongo Cat counts taps only — never records typed text.',
      p2_h: 'Free, no account', p2_p: '100% free under MIT license with no subscriptions, no paid API keys, no ads, and zero telemetry or analytics.',
      p3_h: 'Featherweight Rust', p3_p: 'Built natively without Electron or WebView2. Silky up to 165 Hz and sleeps near ~0% CPU when idle.',
      dl_h2: 'Start using Xure.', dl_lede: 'First release is available for Windows 10 and 11. Run it directly, or build from the Rust source code.',
      dl_doc: 'Documentation', dl_copy: 'Copy', dl_copied: 'Copied',
      ft_left: '© 2026 Xure · MIT License · Lyrics via YouTube Music & LRCLIB · Weather MET Norway',
    },
  };

  let lang = 'id';
  function setLang(next) {
    lang = next === 'en' ? 'en' : 'id';
    document.documentElement.lang = lang;
    const sw = $('#lang-switch');
    if (sw) {
      sw.classList.toggle('en', lang === 'en');
      $$('button', sw).forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.l === lang)));
    }
    $$('[data-i18n]').forEach((el) => {
      const k = el.dataset.i18n;
      if (I18N[lang][k] !== undefined) el.textContent = I18N[lang][k];
    });
    $$('[data-i18n-html]').forEach((el) => {
      const k = el.dataset.i18nHtml;
      if (I18N[lang][k] !== undefined) el.innerHTML = I18N[lang][k];
    });
    updateHydration();
    updatePomoLabel();
    updateLiveActivity(activeLiveKey);
    updateQuickBar();
    updateAmbientStatus();
  }
  $$('#lang-switch button').forEach((b) => b.addEventListener('click', () => setLang(b.dataset.l)));

  // ---------- 2. Navbar, Scroll Progress & Mobile Menu ----------
  const nav = $('#nav');
  const progressBar = $('#scroll-progress');
  const menuBtn = $('#menu-btn');
  if (menuBtn) {
    menuBtn.addEventListener('click', () => {
      const open = nav.classList.toggle('open');
      menuBtn.setAttribute('aria-expanded', String(open));
    });
    $$('.navl a').forEach((a) => a.addEventListener('click', () => {
      nav.classList.remove('open');
      menuBtn.setAttribute('aria-expanded', 'false');
    }));
  }

  // ---------- 3. Blur-in Reveal Observer ----------
  const io = new IntersectionObserver((entries) => {
    entries.forEach((e) => {
      if (e.isIntersecting) { e.target.classList.add('in'); io.unobserve(e.target); }
    });
  }, { threshold: 0.1 });
  $$('.r').forEach((el) => io.observe(el));

  // ---------- 4. Global Click Shockwave & Milestone Particle Engine (0% idle CPU) ----------
  const fxCanvas = $('#fx-overlay-canvas');
  const fxCtx = fxCanvas.getContext('2d');
  let fxW = 0, fxH = 0, fxRunning = false;
  const particles = [];
  const ripples = [];

  function resizeFx() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    fxW = window.innerWidth; fxH = window.innerHeight;
    fxCanvas.width = Math.round(fxW * dpr);
    fxCanvas.height = Math.round(fxH * dpr);
    fxCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }
  resizeFx();
  window.addEventListener('resize', resizeFx, { passive: true });

  function spawnBurst(x, y, color = null, count = 14) {
    if (reduced) return;
    const baseCol = color || BOT_COLORS[botState.color].eye;
    ripples.push({ x, y, r: 8, maxR: 54, a: 0.55, color: baseCol });
    for (let i = 0; i < count; i++) {
      const ang = (Math.PI * 2 * i) / count + (Math.random() - 0.5) * 0.45;
      const spd = 1.6 + Math.random() * 3.8;
      particles.push({
        x, y,
        vx: Math.cos(ang) * spd,
        vy: Math.sin(ang) * spd - 0.8,
        r: 2 + Math.random() * 2.5,
        life: 1,
        decay: 0.02 + Math.random() * 0.018,
        color: baseCol,
      });
    }
    if (!fxRunning) { fxRunning = true; requestAnimationFrame(tickFx); }
  }

  function spawnRipple(x, y) {
    if (reduced) return;
    ripples.push({ x, y, r: 6, maxR: 40, a: 0.34, color: BOT_COLORS[botState.color].eye });
    if (!fxRunning) { fxRunning = true; requestAnimationFrame(tickFx); }
  }

  function tickFx() {
    fxCtx.clearRect(0, 0, fxW, fxH);
    for (let i = ripples.length - 1; i >= 0; i--) {
      const rp = ripples[i];
      rp.r += (rp.maxR - rp.r) * 0.16;
      rp.a *= 0.88;
      if (rp.a < 0.02) { ripples.splice(i, 1); continue; }
      fxCtx.save();
      fxCtx.strokeStyle = rp.color;
      fxCtx.globalAlpha = rp.a;
      fxCtx.lineWidth = 1.5;
      fxCtx.beginPath();
      fxCtx.arc(rp.x, rp.y, rp.r, 0, Math.PI * 2);
      fxCtx.stroke();
      fxCtx.restore();
    }
    for (let i = particles.length - 1; i >= 0; i--) {
      const p = particles[i];
      p.x += p.vx; p.y += p.vy; p.vy += 0.09;
      p.life -= p.decay;
      if (p.life <= 0) { particles.splice(i, 1); continue; }
      fxCtx.save();
      fxCtx.globalAlpha = p.life;
      fxCtx.fillStyle = p.color;
      fxCtx.shadowColor = p.color;
      fxCtx.shadowBlur = 8;
      fxCtx.beginPath();
      fxCtx.arc(p.x, p.y, p.r * p.life, 0, Math.PI * 2);
      fxCtx.fill();
      fxCtx.restore();
    }
    if (particles.length || ripples.length) requestAnimationFrame(tickFx);
    else fxRunning = false;
  }

  document.addEventListener('pointerdown', (e) => {
    if (e.target.closest('input[type="range"]')) return;
    spawnRipple(e.clientX, e.clientY);
  }, { passive: true });

  // ---------- 5. Floating Keystroke Presenter OSD ----------
  const keyOsd = $('#key-osd');
  let osdTimer = null;
  function showKeyOsd(text) {
    if (!keyOsd) return;
    keyOsd.textContent = text;
    keyOsd.classList.add('show');
    clearTimeout(osdTimer);
    osdTimer = setTimeout(() => keyOsd.classList.remove('show'), 1400);
  }

  // ---------- 6. Hero Cursor-Reactive Aurora Ribbon Canvas ----------
  const auroraCanvas = $('#hero-aurora-canvas');
  const aCtx = auroraCanvas.getContext('2d');
  let aW = 0, aH = 0, heroVisible = true;
  let ptrX = window.innerWidth * 0.5, ptrY = window.innerHeight * 0.35;
  let lastPtrX = ptrX, lastPtrY = ptrY, shakeEnergy = 0;

  function resizeAurora() {
    const r = auroraCanvas.parentElement.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    aW = Math.max(320, r.width); aH = Math.max(360, r.height);
    auroraCanvas.width = Math.round(aW * dpr);
    auroraCanvas.height = Math.round(aH * dpr);
    aCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }
  resizeAurora();
  window.addEventListener('resize', resizeAurora, { passive: true });

  const heroObs = new IntersectionObserver((ents) => { heroVisible = ents[0].isIntersecting; }, { threshold: 0 });
  heroObs.observe($('#hero'));

  function drawAurora(ts) {
    aCtx.clearRect(0, 0, aW, aH);
    const t = ts * 0.00055;
    const col = BOT_COLORS[botState.color];
    const px = Math.min(1, Math.max(0, ptrX / window.innerWidth));
    const py = Math.min(1, Math.max(0, ptrY / window.innerHeight));

    const orbs = [
      { x: aW * (0.30 + 0.16 * Math.sin(t * 1.1) + (px - 0.5) * 0.12), y: aH * (0.28 + 0.10 * Math.cos(t * 0.8) + (py - 0.5) * 0.1), r: Math.min(aW, 740) * 0.56, c: col.glow },
      { x: aW * (0.72 + 0.12 * Math.cos(t * 0.9) - (px - 0.5) * 0.10), y: aH * (0.34 + 0.12 * Math.sin(t * 1.2)), r: Math.min(aW, 700) * 0.50, c: 'rgba(88, 166, 255, 0.25)' },
      { x: aW * (0.50 + 0.14 * Math.sin(t * 0.7)), y: aH * 0.74, r: Math.min(aW, 640) * 0.44, c: 'rgba(148, 122, 255, 0.18)' },
    ];
    orbs.forEach((o) => {
      const g = aCtx.createRadialGradient(o.x, o.y, 0, o.x, o.y, o.r);
      g.addColorStop(0, o.c);
      g.addColorStop(1, 'rgba(0,0,0,0)');
      aCtx.fillStyle = g;
      aCtx.beginPath();
      aCtx.arc(o.x, o.y, o.r, 0, Math.PI * 2);
      aCtx.fill();
    });

    aCtx.save();
    aCtx.lineWidth = 1.4;
    for (let i = 0; i < 3; i++) {
      aCtx.beginPath();
      for (let x = 0; x <= aW; x += 28) {
        const y = aH * (0.50 + i * 0.05) + Math.sin(x * 0.0042 + t * (1.2 + i * 0.25) + i * 1.6) * (26 + i * 14);
        if (x === 0) aCtx.moveTo(x, y); else aCtx.lineTo(x, y);
      }
      aCtx.strokeStyle = i === 0 ? col.glow : `rgba(110, 175, 255, ${0.11 - i * 0.025})`;
      aCtx.stroke();
    }
    aCtx.restore();
  }

  // ---------- 7. Cursor Tracking, Spotlight, Micro 3D Tilt & Magnetic CTAs ----------
  $$('.magnetic').forEach((btn) => {
    if (reduced) return;
    btn.addEventListener('pointermove', (e) => {
      const r = btn.getBoundingClientRect();
      btn.style.transform = `translate(${(e.clientX - (r.left + r.width / 2)) * 0.18}px, ${(e.clientY - (r.top + r.height / 2)) * 0.22}px)`;
    });
    btn.addEventListener('pointerleave', () => { btn.style.transform = ''; });
  });

  $$('.card, .hk-card, .priv-card').forEach((card) => {
    card.addEventListener('pointermove', (e) => {
      const r = card.getBoundingClientRect();
      const x = e.clientX - r.left, y = e.clientY - r.top;
      card.style.setProperty('--mx', `${x}px`);
      card.style.setProperty('--my', `${y}px`);
      if (!reduced && card.classList.contains('hk-card')) {
        const rx = ((y / r.height) - 0.5) * -5;
        const ry = ((x / r.width) - 0.5) * 5;
        card.style.transform = `perspective(700px) rotateX(${rx}deg) rotateY(${ry}deg) translateY(-2px)`;
      }
    });
    card.addEventListener('pointerleave', () => {
      if (card.classList.contains('hk-card')) card.style.transform = '';
    });
  });

  // ---------- 8. Fused Living Notch Mascot Engine v3 (src/ui/mascot.rs) ----------
  const BOT_COLORS = {
    emerald: { eye: '#6affbe', core: '#eafff5', glow: 'rgba(58, 226, 146, 0.44)', top: '#48ec9e', bot: '#1cb48a' },
    violet:  { eye: '#d2b4ff', core: '#f6eeff', glow: 'rgba(164, 118, 255, 0.48)', top: '#b28cff', bot: '#6e52ff' },
    cyan:    { eye: '#7eefff', core: '#edfcff', glow: 'rgba(42, 210, 245, 0.46)', top: '#4ee8ff', bot: '#1e90ff' },
    amber:   { eye: '#ffde8a', core: '#fff9e6', glow: 'rgba(255, 190, 74, 0.46)', top: '#ffd25a', bot: '#ff9632' },
    sakura:  { eye: '#ffb4d8', core: '#fff0f7', glow: 'rgba(255, 128, 188, 0.46)', top: '#ff98c8', bot: '#e05aa8' },
  };

  const botState = {
    color: 'emerald', eye: 'pill', mood: 'grooving', hat: 'none', bongo: 'paws',
    hungry: false, bongoPulse: 0, bongoSide: 1,
    petUntil: 0, startledUntil: 0, lastTap: 0,
  };

  function applyAuraCSS() {
    const c = BOT_COLORS[botState.color];
    document.documentElement.style.setProperty('--bot-glow', c.glow);
    document.documentElement.style.setProperty('--bot-col', c.top);
  }
  applyAuraCSS();

  document.addEventListener('pointermove', (e) => {
    const dx = e.clientX - lastPtrX, dy = e.clientY - lastPtrY;
    lastPtrX = ptrX = e.clientX;
    lastPtrY = ptrY = e.clientY;
    shakeEnergy = Math.min(100, shakeEnergy + Math.hypot(dx, dy) * 0.25);
    if (shakeEnergy > 88 && performance.now() > botState.startledUntil) {
      botState.startledUntil = performance.now() + 950;
      shakeEnergy = 0;
    }
    const sh = $('#fm-shell');
    if (sh) {
      const r = sh.getBoundingClientRect();
      if (r.bottom > 0 && r.top < window.innerHeight) {
        sh.style.setProperty('--sx', `${Math.max(0, Math.min(100, ((e.clientX - r.left) / r.width) * 100))}%`);
        sh.style.setProperty('--sy', `${Math.max(0, Math.min(100, ((e.clientY - r.top) / r.height) * 100))}%`);
      }
    }
  }, { passive: true });

  function rrect(ctx, x, y, w, h, r) {
    const rr = Math.min(r, w / 2, h / 2);
    ctx.beginPath();
    ctx.moveTo(x + rr, y);
    ctx.arcTo(x + w, y, x + w, y + h, rr);
    ctx.arcTo(x + w, y + h, x, y + h, rr);
    ctx.arcTo(x, y + h, x, y, rr);
    ctx.arcTo(x, y, x + w, y, rr);
    ctx.closePath();
  }

  function drawHat(ctx, cx, cy, s, col, hat) {
    if (hat === 'none') return;
    ctx.save();
    if (hat === 'coder') {
      ctx.strokeStyle = 'rgba(74, 255, 168, 0.85)';
      ctx.lineWidth = Math.max(1.2, 2.2 * s);
      rrect(ctx, cx - 22 * s, cy - 8 * s, 17 * s, 13 * s, 3 * s); ctx.stroke();
      rrect(ctx, cx + 5 * s, cy - 8 * s, 17 * s, 13 * s, 3 * s); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(cx - 5 * s, cy - 2 * s); ctx.lineTo(cx + 5 * s, cy - 2 * s); ctx.stroke();
    } else if (hat === 'headset') {
      ctx.strokeStyle = col.top;
      ctx.lineWidth = Math.max(1.8, 3.2 * s);
      ctx.beginPath(); ctx.arc(cx, cy - 1 * s, 26 * s, Math.PI * 1.05, Math.PI * 1.95); ctx.stroke();
      ctx.fillStyle = col.top;
      rrect(ctx, cx - 30 * s, cy - 9 * s, 7 * s, 18 * s, 3.5 * s); ctx.fill();
      rrect(ctx, cx + 23 * s, cy - 9 * s, 7 * s, 18 * s, 3.5 * s); ctx.fill();
    } else if (hat === 'wizard') {
      ctx.fillStyle = 'rgba(168, 118, 255, 0.96)';
      ctx.beginPath(); ctx.ellipse(cx, cy - 17 * s, 22 * s, 4.2 * s, 0, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = 'rgba(148, 92, 255, 0.96)';
      ctx.beginPath(); ctx.moveTo(cx - 12 * s, cy - 17 * s); ctx.lineTo(cx + 12 * s, cy - 17 * s); ctx.lineTo(cx + 3 * s, cy - 35 * s); ctx.closePath(); ctx.fill();
      ctx.fillStyle = 'rgba(255, 224, 92, 0.98)';
      ctx.beginPath(); ctx.arc(cx + 3 * s, cy - 35 * s, 3 * s, 0, Math.PI * 2); ctx.fill();
    } else if (hat === 'nightcap') {
      ctx.fillStyle = 'rgba(128, 178, 255, 0.94)';
      ctx.beginPath();
      ctx.moveTo(cx - 15 * s, cy - 16 * s);
      ctx.quadraticCurveTo(cx + 4 * s, cy - 32 * s, cx + 22 * s, cy - 14 * s);
      ctx.lineTo(cx + 12 * s, cy - 14 * s);
      ctx.closePath(); ctx.fill();
      ctx.fillStyle = 'rgba(242, 248, 255, 0.96)';
      ctx.beginPath(); ctx.arc(cx + 22 * s, cy - 14 * s, 3.8 * s, 0, Math.PI * 2); ctx.fill();
    } else if (hat === 'raincoat') {
      ctx.fillStyle = 'rgba(255, 214, 48, 0.94)';
      ctx.beginPath();
      ctx.arc(cx, cy - 14 * s, 19 * s, Math.PI, 0, false);
      ctx.lineTo(cx + 23 * s, cy - 12 * s);
      ctx.lineTo(cx - 23 * s, cy - 12 * s);
      ctx.closePath(); ctx.fill();
    }
    ctx.restore();
  }

  function renderIntegratedFace(canvas, ts, opts = {}) {
    const ctx = canvas.getContext('2d');
    const W = canvas.width, H = canvas.height;
    ctx.clearRect(0, 0, W, H);
    const t = ts * 0.001;
    const col = BOT_COLORS[botState.color];
    const now = performance.now();
    const isHappy = now < botState.petUntil;
    const isStartled = now < botState.startledUntil;
    const mood = isHappy ? 'happy' : isStartled ? 'startled' : botState.mood;
    const scale = Math.min(W / 120, H / 72);
    const mini = !!opts.mini;

    const r = canvas.getBoundingClientRect();
    let gx = 0, gy = 0;
    if (r.width > 0) {
      gx = Math.max(-1, Math.min(1, (ptrX - (r.left + r.width / 2)) / 240));
      gy = Math.max(-1, Math.min(1, (ptrY - (r.top + r.height / 2)) / 240));
    }

    const pulse = 0.5 + 0.5 * Math.sin(t * 2.2);
    const grooveY = mood === 'grooving' ? Math.sin(t * 6.8) * 2.0 * scale : 0;
    const cx = W * 0.5 + gx * 6.5 * scale;
    const cy = H * (mini ? 0.56 : 0.57) + gy * 3.8 * scale + Math.sin(t * 1.9) * 1.5 * scale + grooveY;

    // Breathing internal aura fused into notch glass
    const aura = ctx.createRadialGradient(cx, cy, 0, cx, cy, (48 + pulse * 10) * scale);
    aura.addColorStop(0, col.glow);
    aura.addColorStop(0.55, col.glow.replace(/[\d.]+\)$/, '0.16)'));
    aura.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = aura;
    ctx.fillRect(0, 0, W, H);

    // Grooving acoustic floor waveform
    if (mood === 'grooving' && !mini) {
      ctx.save();
      ctx.strokeStyle = col.top;
      ctx.globalAlpha = 0.55;
      ctx.lineWidth = Math.max(1.2, 2.2 * scale);
      ctx.beginPath();
      for (let i = -30; i <= 30; i += 2) {
        const wy = H * 0.87 + Math.sin(i * 0.24 + t * 9) * (3.2 * scale) * (1 - Math.abs(i) / 36);
        const wx = W * 0.5 + i * scale * 1.55;
        if (i === -30) ctx.moveTo(wx, wy); else ctx.lineTo(wx, wy);
      }
      ctx.stroke();
      ctx.restore();
    }

    // Cheek blush on pet
    if (isHappy) {
      ctx.save();
      ctx.fillStyle = 'rgba(255, 118, 174, 0.45)';
      ctx.beginPath(); ctx.ellipse(cx - 22 * scale, cy + 7.5 * scale, 5.5 * scale, 3.2 * scale, 0, 0, Math.PI * 2); ctx.fill();
      ctx.beginPath(); ctx.ellipse(cx + 22 * scale, cy + 7.5 * scale, 5.5 * scale, 3.2 * scale, 0, 0, Math.PI * 2); ctx.fill();
      ctx.restore();
    }

    const blinkPh = t % 4.1;
    const isBlink = blinkPh > 3.92 && blinkPh < 4.08;
    ctx.save();
    ctx.fillStyle = col.eye;
    ctx.strokeStyle = col.eye;
    ctx.shadowColor = col.top;
    ctx.shadowBlur = (mini ? 8 : 14) * (0.9 + pulse * 0.25);

    const drawEye = (ox, side) => {
      const ex = cx + ox * scale;
      if (mood === 'happy') {
        ctx.lineWidth = Math.max(1.8, 3.8 * scale);
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.arc(ex, cy + 3 * scale, 7.2 * scale, Math.PI * 1.12, Math.PI * 1.88, false);
        ctx.stroke();
      } else if (mood === 'sleeping') {
        ctx.lineWidth = Math.max(1.6, 3.2 * scale);
        ctx.lineCap = 'round';
        ctx.beginPath(); ctx.moveTo(ex - 6.5 * scale, cy + 2 * scale); ctx.lineTo(ex + 6.5 * scale, cy + 2 * scale); ctx.stroke();
      } else if (mood === 'startled') {
        ctx.beginPath(); ctx.arc(ex, cy, 8.2 * scale, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = '#06080d';
        ctx.beginPath(); ctx.arc(ex, cy, 3.2 * scale, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = col.eye;
      } else if (botState.eye === 'visor') {
        if (side < 0) { rrect(ctx, cx - 22 * scale, cy - (isBlink ? 1 : 5) * scale, 44 * scale, (isBlink ? 2 : 10) * scale, 5 * scale); ctx.fill(); }
      } else if (botState.eye === 'round') {
        const rh = isBlink ? 1.5 * scale : 8 * scale;
        ctx.beginPath(); ctx.ellipse(ex, cy, 8 * scale, rh, 0, 0, Math.PI * 2); ctx.fill();
      } else {
        const ph = isBlink ? 2.4 * scale : (mood === 'focused' ? 11.5 * scale : 16.5 * scale);
        rrect(ctx, ex - 5.8 * scale, cy - ph / 2, 11.6 * scale, ph, 5.8 * scale); ctx.fill();
      }
      if (!mini && !isBlink && (mood === 'normal' || mood === 'grooving' || mood === 'charging') && botState.eye !== 'visor') {
        ctx.fillStyle = col.core;
        ctx.beginPath(); ctx.arc(ex - 1.8 * scale, cy - 3.6 * scale, 2.2 * scale, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = col.eye;
      }
    };

    if (botState.eye === 'visor' && mood !== 'happy' && mood !== 'sleeping' && mood !== 'startled') {
      drawEye(0, -1);
    } else {
      drawEye(-13.5, -1);
      drawEye(13.5, 1);
    }
    ctx.restore();

    // Drag-to-Feed hungry open mouth
    if (botState.hungry && !mini) {
      ctx.save();
      ctx.fillStyle = '#ff6b98';
      const mh = (5 + Math.sin(t * 7) * 1.4) * scale;
      ctx.beginPath(); ctx.ellipse(cx, cy + 12 * scale, 6.2 * scale, mh, 0, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = '#07090e';
      ctx.beginPath(); ctx.ellipse(cx, cy + 11 * scale, 4.4 * scale, mh * 0.55, 0, 0, Math.PI * 2); ctx.fill();
      ctx.restore();
    }

    // Tamagotchi Hats (render on giant lab & hero, tiny badge on navbar if non-none)
    if (!mini) drawHat(ctx, cx, cy, scale, col, botState.hat);

    // Focused glasses overlay
    if (mood === 'focused' && !mini && botState.hat !== 'coder') {
      ctx.save();
      ctx.strokeStyle = 'rgba(255,255,255,0.75)';
      ctx.lineWidth = Math.max(1.2, 2.0 * scale);
      rrect(ctx, cx - 22.5 * scale, cy - 7.5 * scale, 18 * scale, 14 * scale, 4 * scale); ctx.stroke();
      rrect(ctx, cx + 4.5 * scale, cy - 7.5 * scale, 18 * scale, 14 * scale, 4 * scale); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(cx - 4.5 * scale, cy); ctx.lineTo(cx + 4.5 * scale, cy); ctx.stroke();
      ctx.restore();
    }

    // Bongo Cat Paws / Drums / Sparks pulse
    if (botState.bongoPulse > 0.02 && !mini) {
      const bp = botState.bongoPulse;
      ctx.save();
      if (botState.bongo === 'paws') {
        const pxL = cx - 28 * scale, pxR = cx + 28 * scale;
        const yL = cy + (botState.bongoSide < 0 ? 11 - bp * 12 : 12) * scale;
        const yR = cy + (botState.bongoSide > 0 ? 11 - bp * 12 : 12) * scale;
        ctx.fillStyle = col.core;
        ctx.shadowColor = col.top; ctx.shadowBlur = 10;
        ctx.beginPath(); ctx.ellipse(pxL, yL, 7 * scale, 5 * scale, -0.25, 0, Math.PI * 2); ctx.fill();
        ctx.beginPath(); ctx.ellipse(pxR, yR, 7 * scale, 5 * scale, 0.25, 0, Math.PI * 2); ctx.fill();
      } else if (botState.bongo === 'drums') {
        ctx.strokeStyle = col.top; ctx.lineWidth = Math.max(1.5, 2.5 * scale);
        ctx.globalAlpha = bp;
        ctx.beginPath(); ctx.arc(cx + botState.bongoSide * 26 * scale, cy + 12 * scale, (14 - bp * 8) * scale, 0, Math.PI * 2); ctx.stroke();
      } else {
        ctx.fillStyle = '#ffe05c'; ctx.globalAlpha = bp;
        for (let k = 0; k < 4; k++) {
          const ang = -Math.PI * 0.8 + k * 0.5 + (botState.bongoSide > 0 ? 0.3 : -0.3);
          ctx.beginPath(); ctx.arc(cx + Math.cos(ang) * (30 + (1 - bp) * 14) * scale, cy + Math.sin(ang) * (18 + (1 - bp) * 10) * scale, 2.4 * scale, 0, Math.PI * 2); ctx.fill();
        }
      }
      ctx.restore();
    }

    if (mood === 'charging' && !mini) {
      ctx.fillStyle = '#ffd65c';
      ctx.font = `700 ${Math.round(13 * scale)}px ${getComputedStyle(document.documentElement).getPropertyValue('--font-sans')}`;
      ctx.fillText('⚡', cx + 26 * scale, cy - 10 * scale);
    }
    if (mood === 'sleeping' && !mini) {
      ctx.fillStyle = col.top;
      ctx.globalAlpha = 0.72;
      ctx.font = `700 ${Math.round(11 * scale)}px ${getComputedStyle(document.documentElement).getPropertyValue('--font-mono')}`;
      const zy = ((t * 14) % 14) * scale * 0.7;
      ctx.fillText('z', cx + 27 * scale, cy - 6 * scale - zy);
      ctx.globalAlpha = 1;
    }
    if (isHappy && !mini) {
      ctx.fillStyle = col.core;
      ctx.font = `700 ${Math.round(11 * scale)}px sans-serif`;
      ctx.fillText('✦', cx - 32 * scale, cy - 10 * scale);
      ctx.fillText('✦', cx + 25 * scale, cy - 14 * scale);
    }
  }

  const navBotCanvas = $('#nav-mascot-canvas');
  const heroBotCanvas = $('#hero-mascot-canvas');
  const filmBotCanvas = $('#film-bot-canvas');
  const labBotCanvas = $('#bot-canvas');
  const botMoodLabel = $('#bot-mood');

  function repaintAllMascots() {
    const now = performance.now();
    renderIntegratedFace(navBotCanvas, now, { mini: true });
    renderIntegratedFace(heroBotCanvas, now);
    renderIntegratedFace(filmBotCanvas, now, { mini: true });
    renderIntegratedFace(labBotCanvas, now);
  }

  function petMascot(ev) {
    botState.petUntil = performance.now() + 1650;
    botState.hungry = false;
    const feedBtn = $('#feed-toggle-btn');
    if (feedBtn) feedBtn.setAttribute('aria-pressed', 'false');
    if (botMoodLabel) botMoodLabel.textContent = 'Happy ^ ^';
    const target = ev?.currentTarget || $('#bot-stage');
    const r = target.getBoundingClientRect();
    spawnBurst(r.left + r.width / 2, r.top + r.height / 2, null, 18);
    repaintAllMascots();
    setTimeout(() => {
      if (botMoodLabel && performance.now() >= botState.petUntil) {
        botMoodLabel.textContent = botState.mood.charAt(0).toUpperCase() + botState.mood.slice(1);
      }
    }, 1700);
  }

  $('#hero-living-notch').addEventListener('click', petMascot);
  $('#bot-stage').addEventListener('click', petMascot);
  $('#bot-stage').addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); petMascot(e); } });
  $('#pet-bot-btn').addEventListener('click', petMascot);

  $$('[data-bot-color]').forEach((b) => b.addEventListener('click', () => {
    botState.color = b.dataset.botColor;
    $$('[data-bot-color]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    applyAuraCSS();
    const r = b.getBoundingClientRect();
    spawnBurst(r.left + r.width / 2, r.top + r.height / 2, BOT_COLORS[botState.color].eye, 10);
    repaintAllMascots();
  }));
  $$('[data-bot-eye]').forEach((b) => b.addEventListener('click', () => {
    botState.eye = b.dataset.botEye;
    $$('[data-bot-eye]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    repaintAllMascots();
  }));
  $$('[data-bot-mood]').forEach((b) => b.addEventListener('click', () => {
    botState.mood = b.dataset.botMood;
    botState.petUntil = 0;
    $$('[data-bot-mood]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    if (botMoodLabel) botMoodLabel.textContent = botState.mood.charAt(0).toUpperCase() + botState.mood.slice(1);
    repaintAllMascots();
  }));
  $$('[data-bot-hat]').forEach((b) => b.addEventListener('click', () => {
    botState.hat = b.dataset.botHat;
    $$('[data-bot-hat]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    repaintAllMascots();
  }));
  $$('[data-bongo]').forEach((b) => b.addEventListener('click', () => {
    botState.bongo = b.dataset.bongo;
    $$('[data-bongo]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    botState.bongoSide *= -1;
    botState.bongoPulse = 1;
    repaintAllMascots();
  }));
  $('#bongo-tap-btn').addEventListener('click', (e) => {
    botState.bongoSide *= -1;
    botState.bongoPulse = 1;
    playMechClick(mechProfile);
    showKeyOsd('Bongo Tap! (' + botState.bongo + ')');
    const r = e.currentTarget.getBoundingClientRect();
    spawnBurst(r.left + r.width / 2, r.top + r.height / 2, BOT_COLORS[botState.color].eye, 8);
    repaintAllMascots();
  });
  $('#feed-toggle-btn').addEventListener('click', (e) => {
    botState.hungry = !botState.hungry;
    e.currentTarget.setAttribute('aria-pressed', String(botState.hungry));
    if (botMoodLabel) botMoodLabel.textContent = botState.hungry ? 'Hungry :O' : botState.mood;
    repaintAllMascots();
  });

  // ---------- 9. Cinema Stage: 7 Silhouettes + 10 Visual Themes + 4 Spring Presets ----------
  const SPRINGS = {
    calm:     { st: 175, da: 26 },
    balanced: { st: 260, da: 25 },
    snappy:   { st: 360, da: 30 },
    bouncy:   { st: 310, da: 17 },
  };
  let springPreset = 'balanced';

  class Spring {
    constructor(v) { this.x = v; this.v = 0; this.t = v; }
    step(dt) {
      const { st, da } = SPRINGS[springPreset];
      const a = -st * (this.x - this.t) - da * this.v;
      this.v += a * dt; this.x += this.v * dt;
      return this.x;
    }
  }

  // Matches all 7 silhouettes from src/theme.rs
  const CHAPTERS = [
    { w: 224, h: 44,  r: 22 }, // 0 Living Notch
    { w: 512, h: 204, r: 30 }, // 1 Music + 4 skins + 5 viz + wave scrubber
    { w: 560, h: 196, r: 32 }, // 2 Karaoke + Dual-Lang
    { w: 520, h: 196, r: 30 }, // 3 Widgets
    { w: 520, h: 196, r: 30 }, // 4 Focus & Live
    { w: 500, h: 146, r: 26 }, // 5 Quick Spotlight
  ];

  const sw = new Spring(CHAPTERS[0].w), sh = new Spring(CHAPTERS[0].h), sr = new Spring(CHAPTERS[0].r);
  const fmShell = $('#fm-shell'), fmShape = $('#fm-shape'), fmRim = $('#fm-rim');
  const fmDotOverlay = $('#fm-dot-overlay'), fmGlowPath = $('#fm-glow-path');
  const fmGooShape = $('#fm-goo-shape'), fmGooPill = $('#fm-goo-pill');
  const dualPill = $('#dual-pill'), fstory = $('#story');
  let activeCh = 0, manualCh = -1, manualScrollY = 0, notchStyle = 'notch';

  function syncNotchPaths(W, H, R) {
    const pth = buildPath(W, H, R, notchStyle);
    fmShape.setAttribute('d', pth);
    fmRim.setAttribute('d', pth);
    fmDotOverlay.setAttribute('d', pth);
    fmGlowPath.setAttribute('d', pth);
    fmGooShape.setAttribute('d', pth);
  }

  function buildPath(W, H, R, style) {
    const cx = 360, x0 = cx - W / 2, x1 = cx + W / 2;
    if (style === 'island' || style === 'dotmatrix') {
      const y0 = 12, y1 = y0 + H, r = Math.min(R, H / 2, 26);
      return `M ${x0 + r},${y0} H ${x1 - r} A ${r},${r} 0 0 1 ${x1},${y0 + r} V ${y1 - r} A ${r},${r} 0 0 1 ${x1 - r},${y1} H ${x0 + r} A ${r},${r} 0 0 1 ${x0},${y1 - r} V ${y0 + r} A ${r},${r} 0 0 1 ${x0 + r},${y0} Z`;
    }
    if (style === 'cyber' || style === 'cassette') {
      const ch = style === 'cassette' ? 10 : Math.min(18, H * 0.25);
      return `M ${x0},0 H ${x1} V ${H - ch} L ${x1 - ch},${H} H ${x0 + ch} L ${x0},${H - ch} Z`;
    }
    if (style === 'stealth') {
      const hh = Math.max(24, H);
      return `M ${x0 + 8},0 H ${x1 - 8} L ${x1 - 2},${hh - 4} Q ${cx},${hh + 3} ${x0 + 2},${hh - 4} Z`;
    }
    if (style === 'edge') {
      const eh = Math.max(H, 40), e = 16;
      return `M ${x0 - e},0 H ${x1 + e} L ${x1},${eh - 6} Q ${x1},${eh} ${x1 - 12},${eh} H ${x0 + 12} Q ${x0},${eh} ${x0},${eh - 6} Z`;
    }
    // notch klasik with concave top ears
    const e = Math.min(20, W * 0.08), r = Math.min(R, H * 0.48, 36);
    return `M ${x0 - e},0 Q ${x0},0 ${x0},${e} V ${H - r} A ${r},${r} 0 0 0 ${x0 + r},${H} H ${x1 - r} A ${r},${r} 0 0 0 ${x1},${H - r} V ${e} Q ${x1},0 ${x1 + e},0 Z`;
  }

  function setChapter(idx) {
    if (idx === activeCh) return;
    activeCh = idx;
    const c = CHAPTERS[idx];
    sw.t = c.w; sh.t = c.h; sr.t = c.r;
    $$('.fm-pg').forEach((p) => p.classList.toggle('on', Number(p.dataset.ch) === idx));
    $$('.fcap').forEach((p, i) => p.classList.toggle('on', i === idx));
    $$('.fm-dot').forEach((d, i) => d.setAttribute('aria-pressed', String(i === idx)));
    const showDual = idx === 0;
    dualPill.classList.toggle('show', showDual);
    fmGooPill.setAttribute('opacity', showDual ? '1' : '0');
    if (reduced) {
      sw.x = c.w; sh.x = c.h; sr.x = c.r;
      syncNotchPaths(c.w, c.h, c.r);
      if (idx === 1) { drawViz($('#film-viz-canvas'), curViz, performance.now()); drawWave(); }
      if (idx === 0) renderIntegratedFace(filmBotCanvas, performance.now(), { mini: true });
    }
    if (idx === 3) drawWxCurve($('#film-wx-canvas'));
  }

  $$('.fm-dot').forEach((d) => d.addEventListener('click', () => {
    manualCh = Number(d.dataset.jump);
    manualScrollY = window.scrollY;
    setChapter(manualCh);
  }));

  $$('[data-style]').forEach((b) => b.addEventListener('click', () => {
    notchStyle = b.dataset.style;
    fmShell.setAttribute('data-notch-style', notchStyle);
    $$('[data-style]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    if (reduced) syncNotchPaths(sw.x, sh.x, sr.x);
    else sw.v += 180; // tactile spring kick
    showKeyOsd(`Silhouette: ${notchStyle}`);
  }));

  $$('[data-theme]').forEach((b) => b.addEventListener('click', () => {
    const th = b.dataset.theme;
    fmShell.setAttribute('data-notch-theme', th);
    $$('[data-theme]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    const r = b.getBoundingClientRect();
    spawnBurst(r.left + r.width / 2, r.top + r.height / 2, null, 10);
    showKeyOsd(`Theme: ${th}`);
  }));

  $$('[data-spring]').forEach((b) => b.addEventListener('click', () => {
    springPreset = b.dataset.spring;
    $$('[data-spring]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    sw.v += (springPreset === 'bouncy' ? 480 : 280);
    sh.v += 120;
    showKeyOsd(`Spring: ${springPreset}`);
  }));

  // ---------- 10. 4 Player Skins + 5 Audio Visualizers + Interactive Waveform Scrubber ----------
  let curSkin = 'cassette', curViz = 'bars', cardViz = 'bars';
  const skinArt = $('#film-skin-art');
  $$('[data-skin]').forEach((b) => b.addEventListener('click', () => {
    curSkin = b.dataset.skin;
    $$('[data-skin]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    if (curSkin === 'cassette') {
      skinArt.className = 'skin-cassette';
      skinArt.innerHTML = '<div class="cass-strip"></div><div class="cass-reels"><i class="cass-reel"></i><i class="cass-reel"></i></div>';
    } else {
      skinArt.className = `skin-${curSkin}`;
      skinArt.innerHTML = '';
    }
  }));
  $$('[data-viz]').forEach((b) => b.addEventListener('click', () => {
    curViz = b.dataset.viz;
    $$('[data-viz]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    if (reduced) drawViz($('#film-viz-canvas'), curViz, performance.now());
  }));
  $$('[data-cviz]').forEach((b) => b.addEventListener('click', () => {
    cardViz = b.dataset.cviz;
    $$('[data-cviz]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    if (reduced) drawViz($('#card-viz-canvas'), cardViz, performance.now());
  }));

  function drawViz(canvas, mode, ts) {
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const W = canvas.width, H = canvas.height;
    ctx.clearRect(0, 0, W, H);
    const t = ts * 0.004;
    const col = BOT_COLORS[botState.color];
    const grad = ctx.createLinearGradient(0, 0, W, 0);
    grad.addColorStop(0, col.top);
    grad.addColorStop(0.5, '#58a6ff');
    grad.addColorStop(1, '#c084fc');

    if (mode === 'bars') {
      const n = 22, gap = 4, bw = (W - gap * (n - 1)) / n;
      ctx.fillStyle = grad;
      for (let i = 0; i < n; i++) {
        const amp = 0.22 + 0.78 * Math.abs(Math.sin(t * 1.1 + i * 0.45) * Math.cos(t * 0.55 + i * 0.22));
        const bh = Math.max(4, amp * (H - 6));
        rrect(ctx, i * (bw + gap), H - bh - 2, bw, bh, 3);
        ctx.fill();
      }
    } else if (mode === 'jelly') {
      ctx.beginPath();
      ctx.moveTo(0, H);
      for (let x = 0; x <= W; x += 6) {
        const y = H * 0.55 + Math.sin(x * 0.045 + t * 2) * (H * 0.28) + Math.cos(x * 0.09 - t * 1.4) * (H * 0.14);
        ctx.lineTo(x, y);
      }
      ctx.lineTo(W, H); ctx.closePath();
      ctx.fillStyle = col.glow; ctx.fill();
      ctx.strokeStyle = col.top; ctx.lineWidth = 2.2; ctx.stroke();
    } else if (mode === 'halo') {
      const cx = W / 2, cy = H / 2, baseR = Math.min(W, H) * 0.24;
      ctx.save(); ctx.strokeStyle = grad; ctx.lineWidth = 2.5;
      ctx.beginPath();
      for (let i = 0; i <= 48; i++) {
        const a = (i / 48) * Math.PI * 2;
        const rr = baseR + Math.sin(a * 6 + t * 2.2) * (H * 0.14) + Math.cos(a * 3 - t) * 3;
        const x = cx + Math.cos(a) * rr * 1.8, y = cy + Math.sin(a) * rr;
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.closePath(); ctx.stroke(); ctx.restore();
    } else if (mode === 'wave') {
      ctx.strokeStyle = grad; ctx.lineWidth = 2;
      ctx.beginPath();
      for (let x = 0; x <= W; x += 4) {
        const env = Math.sin((x / W) * Math.PI);
        const y = H / 2 + Math.sin(x * 0.07 + t * 2.4) * (H * 0.36) * env;
        if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.stroke();
    } else {
      // Analog VU meter needles
      const drawMeter = (cx, ph) => {
        const r = Math.min(H * 0.72, 34);
        ctx.strokeStyle = 'rgba(255,255,255,0.22)'; ctx.lineWidth = 2;
        ctx.beginPath(); ctx.arc(cx, H - 4, r, Math.PI * 1.15, Math.PI * 1.85); ctx.stroke();
        const ang = Math.PI * (1.2 + (0.5 + 0.45 * Math.sin(t * 1.4 + ph)) * 0.62);
        ctx.strokeStyle = ang > Math.PI * 1.72 ? '#ff6b98' : col.top;
        ctx.lineWidth = 2.4;
        ctx.beginPath(); ctx.moveTo(cx, H - 4); ctx.lineTo(cx + Math.cos(ang) * r, H - 4 + Math.sin(ang) * r); ctx.stroke();
      };
      drawMeter(W * 0.28, 0);
      drawMeter(W * 0.72, 1.3);
    }
  }

  // Interactive Waveform Scrubber
  const waveCanvas = $('#film-wave-canvas');
  const waveCur = $('#wave-cur'), waveTip = $('#wave-tip'), filmTrackTime = $('#film-track-time');
  const waveBins = Array.from({ length: 56 }, (_, i) => 0.25 + 0.72 * Math.abs(Math.sin(i * 0.42) * Math.cos(i * 0.13)));
  let waveProg = 0.44, waveTotalSec = 228;

  function fmtTime(s) {
    const m = Math.floor(s / 60), sec = Math.floor(s % 60);
    return `${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}`;
  }
  function drawWave() {
    if (!waveCanvas) return;
    const ctx = waveCanvas.getContext('2d');
    const W = waveCanvas.width, H = waveCanvas.height;
    ctx.clearRect(0, 0, W, H);
    const col = BOT_COLORS[botState.color];
    const step = W / waveBins.length;
    waveBins.forEach((v, i) => {
      const p = i / waveBins.length;
      const bh = Math.max(4, v * (H - 4));
      ctx.fillStyle = p <= waveProg ? col.top : 'rgba(255,255,255,0.22)';
      rrect(ctx, i * step + 1, (H - bh) / 2, Math.max(2, step - 2.4), bh, 2);
      ctx.fill();
    });
  }
  if (waveCanvas) {
    waveCanvas.addEventListener('pointermove', (e) => {
      const r = waveCanvas.getBoundingClientRect();
      const p = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
      waveTip.textContent = fmtTime(p * waveTotalSec);
    });
    waveCanvas.addEventListener('pointerleave', () => { waveTip.textContent = fmtTime(waveTotalSec); });
    waveCanvas.addEventListener('click', (e) => {
      const r = waveCanvas.getBoundingClientRect();
      waveProg = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
      const tStr = fmtTime(waveProg * waveTotalSec);
      waveCur.textContent = tStr; filmTrackTime.textContent = tStr;
      drawWave();
    });
  }

  // ---------- 11. 8-Channel Procedural Ambient Mixer (Web Audio API) ----------
  let audioCtx = null;
  const ambNodes = {};
  const ambLevels = { rain: 0, brown: 0, pink: 0, ocean: 0, fire: 0, wind: 0, crickets: 0, vinyl: 0 };

  function ensureAudio() {
    if (!audioCtx) audioCtx = new (window.AudioContext || window.webkitAudioContext)();
    if (audioCtx.state === 'suspended') audioCtx.resume();
    return audioCtx;
  }

  function makeNoiseBuffer(ctx, type) {
    const len = ctx.sampleRate * 2;
    const buf = ctx.createBuffer(1, len, ctx.sampleRate);
    const d = buf.getChannelData(0);
    let last = 0, b0 = 0, b1 = 0, b2 = 0;
    for (let i = 0; i < len; i++) {
      const w = Math.random() * 2 - 1;
      if (type === 'brown') { last = (last + 0.02 * w) / 1.02; d[i] = last * 3.1; }
      else if (type === 'pink') { b0 = 0.997 * b0 + w * 0.029; b1 = 0.985 * b1 + w * 0.032; b2 = 0.950 * b2 + w * 0.048; d[i] = (b0 + b1 + b2 + w * 0.02) * 0.85; }
      else if (type === 'vinyl') { d[i] = Math.random() > 0.997 ? (Math.random() * 2 - 1) * 0.9 : w * 0.025; }
      else if (type === 'fire') { d[i] = (Math.random() > 0.992 ? (Math.random() * 2 - 1) * 0.75 : 0) + w * 0.09; }
      else d[i] = w * 0.45;
    }
    return buf;
  }

  function setAmbChannel(ch, val01) {
    ambLevels[ch] = val01;
    const slider = $(`[data-amb-ch="${ch}"]`);
    if (slider) slider.value = Math.round(val01 * 100);
    if (val01 <= 0.005) {
      if (ambNodes[ch]) {
        try { ambNodes[ch].gain.gain.setTargetAtTime(0, audioCtx.currentTime, 0.06); } catch {}
      }
      updateAmbientStatus();
      return;
    }
    const ctx = ensureAudio();
    if (!ambNodes[ch]) {
      const gain = ctx.createGain();
      gain.gain.value = 0;
      gain.connect(ctx.destination);
      if (ch === 'crickets') {
        const osc = ctx.createOscillator(), lfo = ctx.createOscillator(), lg = ctx.createGain();
        osc.type = 'sine'; osc.frequency.value = 4150;
        lfo.frequency.value = 6.2; lg.gain.value = 0.5;
        const mg = ctx.createGain(); mg.gain.value = 0.06;
        lfo.connect(lg); lg.connect(mg.gain);
        osc.connect(mg); mg.connect(gain);
        osc.start(); lfo.start();
      } else {
        const src = ctx.createBufferSource();
        src.buffer = makeNoiseBuffer(ctx, ch === 'brown' ? 'brown' : ch === 'pink' ? 'pink' : ch === 'vinyl' ? 'vinyl' : ch === 'fire' ? 'fire' : 'white');
        src.loop = true;
        const filt = ctx.createBiquadFilter();
        if (ch === 'rain') { filt.type = 'bandpass'; filt.frequency.value = 1750; filt.Q.value = 0.65; }
        else if (ch === 'ocean') {
          filt.type = 'lowpass'; filt.frequency.value = 340;
          const lfo = ctx.createOscillator(), lg = ctx.createGain();
          lfo.frequency.value = 0.14; lg.gain.value = 180;
          lfo.connect(lg); lg.connect(filt.frequency); lfo.start();
        } else if (ch === 'wind') {
          filt.type = 'bandpass'; filt.frequency.value = 520; filt.Q.value = 1.6;
          const lfo = ctx.createOscillator(), lg = ctx.createGain();
          lfo.frequency.value = 0.18; lg.gain.value = 240;
          lfo.connect(lg); lg.connect(filt.frequency); lfo.start();
        } else if (ch === 'fire') { filt.type = 'lowpass'; filt.frequency.value = 980; }
        else if (ch === 'vinyl') { filt.type = 'highpass'; filt.frequency.value = 1200; }
        else { filt.type = 'lowpass'; filt.frequency.value = 700; }
        src.connect(filt); filt.connect(gain); src.start();
      }
      ambNodes[ch] = { gain };
    }
    const maxGain = ch === 'crickets' ? 0.12 : ch === 'vinyl' ? 0.25 : 0.28;
    ambNodes[ch].gain.gain.setTargetAtTime(val01 * maxGain, ctx.currentTime, 0.08);
    updateAmbientStatus();
  }

  function updateAmbientStatus() {
    const el = $('#amb-status');
    if (!el) return;
    const active = Object.values(ambLevels).filter((v) => v > 0.01).length;
    el.textContent = active > 0
      ? (lang === 'en' ? `${active} channel(s) playing` : `${active} kanal aktif`)
      : I18N[lang].amb_idle;
  }

  $$('[data-amb-ch]').forEach((s) => s.addEventListener('input', () => setAmbChannel(s.dataset.ambCh, Number(s.value) / 100)));
  $('#amb-mute-btn').addEventListener('click', () => { Object.keys(ambLevels).forEach((k) => setAmbChannel(k, 0)); });
  const AMB_PRESETS = {
    focus: { rain: 0.45, brown: 0.35, pink: 0, ocean: 0, fire: 0, wind: 0, crickets: 0, vinyl: 0.2 },
    camp:  { rain: 0, brown: 0, pink: 0, ocean: 0, fire: 0.55, wind: 0.3, crickets: 0.35, vinyl: 0 },
    cafe:  { rain: 0.3, brown: 0, pink: 0.25, ocean: 0, fire: 0, wind: 0, crickets: 0, vinyl: 0.65 },
  };
  $$('[data-amb-preset]').forEach((b) => b.addEventListener('click', () => {
    const p = AMB_PRESETS[b.dataset.ambPreset];
    Object.entries(p).forEach(([k, v]) => setAmbChannel(k, v));
    showKeyOsd(`Ambient: ${b.textContent}`);
  }));

  // ---------- 12. Mechanical Keyboard Switch Synth (src/system/mech_sound.rs) ----------
  const MECH_PROFILES = {
    thocky:     { down: 185, up: 310, clickMix: 0.42, dur: 0.055 },
    creamy:     { down: 360, up: 520, clickMix: 0.34, dur: 0.048 },
    typewriter: { down: 980, up: 1380, clickMix: 0.72, dur: 0.036 },
    soft:       { down: 260, up: 420, clickMix: 0.18, dur: 0.042 },
  };
  let mechProfile = 'thocky';

  function playMechClick(name) {
    try {
      const ctx = ensureAudio();
      const pr = MECH_PROFILES[name] || MECH_PROFILES.thocky;
      const now = ctx.currentTime;
      const osc = ctx.createOscillator(), og = ctx.createGain();
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(pr.down, now);
      osc.frequency.exponentialRampToValueAtTime(Math.max(60, pr.down * 0.42), now + pr.dur);
      og.gain.setValueAtTime(0.28, now);
      og.gain.exponentialRampToValueAtTime(0.001, now + pr.dur);
      osc.connect(og); og.connect(ctx.destination);
      osc.start(now); osc.stop(now + pr.dur + 0.01);

      const nBuf = ctx.createBuffer(1, Math.floor(ctx.sampleRate * 0.018), ctx.sampleRate);
      const d = nBuf.getChannelData(0);
      for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / d.length);
      const nSrc = ctx.createBufferSource(); nSrc.buffer = nBuf;
      const nF = ctx.createBiquadFilter(); nF.type = 'highpass'; nF.frequency.value = name === 'typewriter' ? 2800 : 1400;
      const nG = ctx.createGain(); nG.gain.value = pr.clickMix * 0.25;
      nSrc.connect(nF); nF.connect(nG); nG.connect(ctx.destination);
      nSrc.start(now);
    } catch {}
  }

  $$('[data-mech]').forEach((b) => b.addEventListener('click', () => {
    mechProfile = b.dataset.mech;
    $$('[data-mech]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    playMechClick(mechProfile);
    showKeyOsd(`Switch: ${mechProfile}`);
  }));
  $$('.mech-key').forEach((btn) => btn.addEventListener('click', () => {
    playMechClick(mechProfile);
    botState.bongoSide *= -1;
    botState.bongoPulse = 1;
    btn.classList.add('down');
    setTimeout(() => btn.classList.remove('down'), 110);
    showKeyOsd(`Key OSD: ${btn.dataset.klabel}`);
    repaintAllMascots();
  }));

  // ---------- 13. Karaoke Dual-Lang, Sync & Floating Mode ----------
  const KARAOKE_PAIRS = [
    ['Lampu kota menyala di atas kaca tenang', 'City lights glow softly across calm glass'],
    ['Hujan tipis jatuh di tepi layar', 'Soft rain drifts down the edge of the screen'],
    ['Detik berjalan tanpa suara mesin', 'Seconds roll by without a sound of fans'],
  ];
  let syncOffset = 0, kIdx = 0, dualOn = true;
  const kLine = $('#card-karaoke-line'), kSub = $('#card-karaoke-sub'), kVal = $('#card-sync-val');

  function renderKaraoke() {
    const [main, sub] = KARAOKE_PAIRS[kIdx];
    const words = main.split(' ');
    kLine.innerHTML = words.map((w, i) => `<span class="k-word" style="transition-delay:${i * 75}ms">${w}</span>`).join(' ');
    kSub.textContent = sub;
    kSub.style.display = dualOn ? '' : 'none';
    setTimeout(() => $$('.k-word', kLine).forEach((w) => w.classList.add('lit')), 40);
  }
  renderKaraoke();
  setInterval(() => { if (!reduced) { kIdx = (kIdx + 1) % KARAOKE_PAIRS.length; renderKaraoke(); } }, 3600);

  $('#card-sync-m').addEventListener('click', () => { syncOffset -= 0.5; kVal.textContent = `${syncOffset.toFixed(1)}s`; });
  $('#card-sync-p').addEventListener('click', () => { syncOffset += 0.5; kVal.textContent = `${syncOffset.toFixed(1)}s`; });
  $('#card-sync-mv').addEventListener('click', () => { syncOffset = -12; kVal.textContent = '-12.0s'; });
  $('#card-duallang-btn').addEventListener('click', (e) => {
    dualOn = !dualOn;
    e.currentTarget.setAttribute('aria-pressed', String(dualOn));
    kSub.style.display = dualOn ? '' : 'none';
  });
  $('#card-float-btn').addEventListener('click', (e) => {
    const on = $('#card-karaoke-box').classList.toggle('floating');
    e.currentTarget.setAttribute('aria-pressed', String(on));
  });

  // ---------- 14. Weather Curve, Hydration, Pomodoro & Live Activities ----------
  function drawWxCurve(canvas) {
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const W = canvas.width, H = canvas.height;
    ctx.clearRect(0, 0, W, H);
    const pts = [28, 29, 30, 31, 29, 27], hrs = ['12h', '13h', '14h', '15h', '16h', '17h'];
    const padX = 24, padY = 20, step = (W - padX * 2) / (pts.length - 1);
    const mapY = (t) => padY + ((32 - t) / 7) * (H - padY * 2 - 12);
    const g = ctx.createLinearGradient(0, 0, W, 0);
    g.addColorStop(0, '#409cff'); g.addColorStop(0.55, '#f7b955'); g.addColorStop(1, '#32d583');
    ctx.strokeStyle = g; ctx.lineWidth = 3; ctx.lineCap = 'round';
    ctx.beginPath();
    pts.forEach((v, i) => {
      const x = padX + i * step, y = mapY(v);
      if (i === 0) ctx.moveTo(x, y);
      else { const px = padX + (i - 1) * step; ctx.bezierCurveTo((px + x) / 2, mapY(pts[i - 1]), (px + x) / 2, y, x, y); }
    });
    ctx.stroke();
    ctx.font = '600 10.5px sans-serif'; ctx.textAlign = 'center';
    pts.forEach((v, i) => {
      const x = padX + i * step, y = mapY(v);
      ctx.fillStyle = '#fff'; ctx.beginPath(); ctx.arc(x, y, 3.2, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = 'rgba(255,255,255,0.88)'; ctx.fillText(`${v}°`, x, y - 8);
      ctx.fillStyle = 'rgba(180,192,212,0.72)'; ctx.fillText(hrs[i], x, H - 4);
    });
  }
  drawWxCurve($('#card-wx-canvas'));

  let cups = 5;
  function updateHydration() {
    $('#hydro-readout').textContent = lang === 'en' ? `Hydration today: ${cups} / 8 glasses` : `Hidrasi hari ini: ${cups} / 8 gelas`;
  }
  updateHydration();
  $('#hydro-add-btn').addEventListener('click', (e) => {
    cups = cups >= 8 ? 1 : cups + 1;
    updateHydration();
    const r = e.currentTarget.getBoundingClientRect();
    spawnBurst(r.left + r.width / 2, r.top + r.height / 2, '#58a6ff', cups === 8 ? 24 : 12);
    if (cups === 8) showKeyOsd('8/8 Hydration Goal!');
  });

  // Pomodoro
  let pomoSec = 1500, pomoTimer = null;
  function updatePomoLabel() { $('#pomo-toggle').textContent = pomoTimer ? I18N[lang].pomo_pause : I18N[lang].pomo_start; }
  function renderPomo() { $('#pomo-clock').textContent = fmtTime(pomoSec); }
  $('#pomo-toggle').addEventListener('click', () => {
    if (pomoTimer) { clearInterval(pomoTimer); pomoTimer = null; }
    else { pomoTimer = setInterval(() => { pomoSec = pomoSec > 0 ? pomoSec - 1 : 1500; renderPomo(); }, 1000); }
    $('#pomo-toggle').setAttribute('aria-pressed', String(Boolean(pomoTimer)));
    updatePomoLabel();
  });
  $('#pomo-reset').addEventListener('click', () => { clearInterval(pomoTimer); pomoTimer = null; pomoSec = 1500; renderPomo(); $('#pomo-toggle').setAttribute('aria-pressed', 'false'); updatePomoLabel(); });

  // Live Activities Switcher
  const LIVE_ACTS = {
    ai: {
      id: ['AI Agent Bridge', 'agent-status.json', 'Build selesai · 0 error · siap ditinjau'],
      en: ['AI Agent Bridge', 'agent-status.json', 'Build complete · 0 errors · ready to review'],
    },
    usb: {
      id: ['USB Plug-in HUD', 'Mounted E:\\', 'SanDisk Extreme 128 GB terhubung'],
      en: ['USB Plug-in HUD', 'Mounted E:\\', 'SanDisk Extreme 128 GB connected'],
    },
    prompter: {
      id: ['Notch Teleprompter', 'Auto-scroll', 'Tepat di bawah webcam — mata tetap lurus'],
      en: ['Notch Teleprompter', 'Auto-scroll', 'Right below your webcam for natural eye contact'],
    },
    eye: {
      id: ['20-20-20 Eye-Break', '00:20', 'Tatap objek 6 meter · tarik napas perlahan'],
      en: ['20-20-20 Eye-Break', '00:20', 'Look 20 ft away · breathe slowly'],
    },
    dl: {
      id: ['Download Watcher', '78% · 14 MB/s', 'xure-release.zip hampir selesai'],
      en: ['Download Watcher', '78% · 14 MB/s', 'xure-release.zip almost done'],
    },
  };
  let activeLiveKey = 'ai';
  function updateLiveActivity(k) {
    activeLiveKey = k;
    const [t, b, d] = LIVE_ACTS[k][lang];
    $('#live-act-title').textContent = t;
    $('#live-act-badge').textContent = b;
    $('#live-act-desc').textContent = d;
  }
  $$('[data-lact]').forEach((btn) => btn.addEventListener('click', () => {
    $$('[data-lact]').forEach((x) => x.setAttribute('aria-pressed', String(x === btn)));
    updateLiveActivity(btn.dataset.lact);
  }));

  // ---------- 15. Quick Bar, 6 Profiles & Boss-Key Privacy Mask ----------
  const qIn = $('#card-q-input'), qOut = $('#card-q-out');
  function updateQuickBar() {
    const raw = (qIn.value || '').trim().toLowerCase();
    const themeCmds = {
      '>liquid': ['Liquid Glass', 'tema'], '>obsidian': ['Obsidian', 'tema'], '>crystal': ['Crystal Light', 'tema'],
      '>nord': ['Nord Frost', 'tema'], '>mocha': ['Catppuccin Mocha', 'tema'], '>titanium': ['Titanium', 'tema'],
      '>neon': ['Cyber Neon', 'tema'], '>crt': ['CRT Green', 'tema'], '>paper': ['Matte Paper', 'tema'], '>nothing': ['Nothing Mono', 'tema'],
    };
    const styleCmds = {
      '>notch': ['Notch Klasik', 'siluet'], '>island': ['Pulau Melayang', 'siluet'], '>cyber': ['Cyber HUD', 'siluet'],
      '>edge': ['Tepi Laser', 'siluet'], '>stealth': ['Garis Tipis', 'siluet'], '>dotmatrix': ['Dot Matrix', 'siluet'], '>cassette': ['Bingkai Kaset', 'siluet'],
    };
    if (themeCmds[raw]) {
      const k = raw.slice(1); fmShell.setAttribute('data-notch-theme', k);
      qOut.innerHTML = `<strong>${themeCmds[raw][0]}</strong><span>${lang === 'en' ? 'Theme applied live' : 'Tema aktif di panggung'}</span>`;
    } else if (styleCmds[raw]) {
      const k = raw.slice(1); notchStyle = k; fmShell.setAttribute('data-notch-style', k);
      qOut.innerHTML = `<strong>${styleCmds[raw][0]}</strong><span>${lang === 'en' ? 'Silhouette applied live' : 'Siluet aktif di panggung'}</span>`;
    } else if (raw === '>win') {
      qOut.innerHTML = `<strong>Window Switcher</strong><span>${lang === 'en' ? 'Jump to any open window' : 'Lompat ke jendela aktif'}</span>`;
    } else {
      const expr = raw.replace(/=$/, '').replace(/[^0-9+\-*/().\s]/g, '');
      try {
        const res = expr ? Function(`"use strict"; return (${expr})`)() : 0;
        qOut.innerHTML = Number.isFinite(res)
          ? `<strong>${Number(res.toFixed(4))}</strong><span>${I18N[lang].q_calc_hint}</span>`
          : `<strong>—</strong><span>125*4= · &gt;crt · &gt;dotmatrix · &gt;win</span>`;
      } catch { qOut.innerHTML = `<strong>—</strong><span>125*4= · &gt;crt · &gt;nothing</span>`; }
    }
  }
  qIn.addEventListener('input', updateQuickBar);
  $$('[data-qchip]').forEach((c) => c.addEventListener('click', () => { qIn.value = c.dataset.qchip; updateQuickBar(); }));

  $('#boss-key-btn').addEventListener('click', (e) => {
    const on = $('#boss-mask-target').classList.toggle('boss-blur');
    e.currentTarget.setAttribute('aria-pressed', String(on));
    showKeyOsd(on ? 'Boss-Key ON (Ctrl+Alt+H)' : 'Boss-Key OFF');
  });

  const PROFILES = {
    balanced: { theme: 'liquid', style: 'notch', spring: 'balanced' },
    cinematic: { theme: 'neon', style: 'island', spring: 'calm' },
    minimal: { theme: 'obsidian', style: 'stealth', spring: 'snappy' },
    performance: { theme: 'obsidian', style: 'edge', spring: 'snappy' },
    gaming: { theme: 'nothing', style: 'cyber', spring: 'bouncy' },
    stream: { theme: 'crt', style: 'dotmatrix', spring: 'balanced' },
  };
  $$('[data-prof]').forEach((b) => b.addEventListener('click', () => {
    const p = PROFILES[b.dataset.prof];
    $$('[data-prof]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    fmShell.setAttribute('data-notch-theme', p.theme);
    notchStyle = p.style; fmShell.setAttribute('data-notch-style', p.style);
    springPreset = p.spring;
    $$('[data-theme]').forEach((x) => x.setAttribute('aria-pressed', String(x.dataset.theme === p.theme)));
    $$('[data-style]').forEach((x) => x.setAttribute('aria-pressed', String(x.dataset.style === p.style)));
    $$('[data-spring]').forEach((x) => x.setAttribute('aria-pressed', String(x.dataset.spring === p.spring)));
    if (reduced) syncNotchPaths(sw.x, sh.x, sr.x);
    showKeyOsd(`Profile: ${b.dataset.prof}`);
  }));

  // ---------- 16. File Shelf, Batch ZIP, Real Web Crypto SHA-256 & Offline QR ----------
  const trayMsg = $('#tray-msg');
  $('#tray-conv-btn').addEventListener('click', () => {
    trayMsg.textContent = lang === 'en' ? 'Converted → xure-demo.jpg (local)' : 'Selesai → xure-demo.jpg (lokal)';
  });
  $('#tray-zip-btn').addEventListener('click', () => {
    trayMsg.textContent = lang === 'en' ? 'Archived → xure-shelf.zip (demo)' : 'Arsip → xure-shelf.zip (demo)';
  });
  $('#tray-sha-btn').addEventListener('click', async (e) => {
    try {
      const data = new TextEncoder().encode('Xure Notch v1.0 · Zero Telemetry · MIT License');
      const buf = await crypto.subtle.digest('SHA-256', data);
      const hex = Array.from(new Uint8Array(buf)).map((b) => b.toString(16).padStart(2, '0')).join('');
      trayMsg.textContent = `SHA-256: ${hex.slice(0, 16)}…`;
      const r = e.currentTarget.getBoundingClientRect();
      spawnBurst(r.left + r.width / 2, r.top + r.height / 2, '#32d583', 12);
    } catch { trayMsg.textContent = 'SHA-256 unavailable'; }
  });

  (function drawQr() {
    const c = $('#card-qr-canvas'), ctx = c.getContext('2d'), S = 21, cell = c.width / S;
    ctx.fillStyle = '#ffffff'; ctx.fillRect(0, 0, c.width, c.height); ctx.fillStyle = '#080b10';
    const finder = (gx, gy) => {
      for (let y = 0; y < 7; y++) for (let x = 0; x < 7; x++) {
        if (x === 0 || x === 6 || y === 0 || y === 6 || (x >= 2 && x <= 4 && y >= 2 && y <= 4)) ctx.fillRect((gx + x) * cell, (gy + y) * cell, cell, cell);
      }
    };
    finder(1, 1); finder(S - 8, 1); finder(1, S - 8);
    let seed = 9371;
    for (let y = 1; y < S - 1; y++) for (let x = 1; x < S - 1; x++) {
      if ((x < 9 && y < 9) || (x >= S - 9 && y < 9) || (x < 9 && y >= S - 9)) continue;
      seed = (seed * 1103515245 + 12345) & 0x7fffffff;
      if (seed % 3 === 0) ctx.fillRect(x * cell, y * cell, cell, cell);
    }
  })();

  // ---------- 17. Per-App Mixer, Output Switcher & Extra Dimmer ----------
  $$('[data-mix]').forEach((s) => s.addEventListener('input', () => { $(`#mix-${s.dataset.mix}`).textContent = `${s.value}%`; }));
  const outputs = ['Speakers', 'Headphones', 'TWS Buds'];
  let outIdx = 0;
  $('#audio-out-btn').addEventListener('click', () => { outIdx = (outIdx + 1) % outputs.length; $('#audio-out-btn').textContent = outputs[outIdx]; });
  $('#dimmer-btn').addEventListener('click', (e) => {
    const on = e.currentTarget.getAttribute('aria-pressed') !== 'true';
    e.currentTarget.setAttribute('aria-pressed', String(on));
    $('#ergo-preview').style.filter = on ? 'brightness(0.42)' : '';
  });
  const plans = { id: ['Seimbang', 'Hemat Daya', 'Performa Tinggi'], en: ['Balanced', 'Power Saver', 'High Perf'] };
  let pIdx = 0;
  $('#power-plan-btn').addEventListener('click', () => { pIdx = (pIdx + 1) % 3; $('#power-plan-btn').textContent = plans[lang][pIdx]; });

  // ---------- 18. Tab Ergonomics + 5-Format Color Loupe w/ Live WCAG & Harmonies ----------
  $('#ergo-ghost-btn').addEventListener('click', (e) => {
    const on = $('#ergo-capsule').classList.toggle('ghost');
    e.currentTarget.setAttribute('aria-pressed', String(on));
  });
  $('#ergo-strip-btn').addEventListener('click', (e) => {
    const on = $('#ergo-capsule').classList.toggle('strip');
    e.currentTarget.setAttribute('aria-pressed', String(on));
  });
  $('#ergo-shake-btn').addEventListener('click', () => {
    botState.startledUntil = performance.now() + 900;
    const cap = $('#ergo-capsule');
    cap.style.transform = 'scale(1.14)';
    showKeyOsd('Shake-to-Summon!');
    setTimeout(() => { cap.style.transform = ''; }, 280);
  });

  const SWATCHES = [
    { hex: '#409CFF', tw: 'sky-400',     rgb: [64, 156, 255] },
    { hex: '#4AFF80', tw: 'emerald-400', rgb: [74, 255, 128] },
    { hex: '#FF3B30', tw: 'red-500',     rgb: [255, 59, 48] },
    { hex: '#CBA6F7', tw: 'purple-300',  rgb: [203, 166, 247] },
    { hex: '#EBB26C', tw: 'amber-300',   rgb: [235, 178, 108] },
  ];
  let swIdx = 0, cfmt = 'hex', harmMode = 'comp';

  function rgbToHsl([r, g, b]) {
    r /= 255; g /= 255; b /= 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
    let h = 0, s = 0, l = (max + min) / 2;
    if (d) {
      s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
      if (max === r) h = ((g - b) / d + (g < b ? 6 : 0)) * 60;
      else if (max === g) h = ((b - r) / d + 2) * 60;
      else h = ((r - g) / d + 4) * 60;
    }
    return [Math.round(h), Math.round(s * 100), Math.round(l * 100)];
  }
  function relLum([r, g, b]) {
    const f = (c) => { c /= 255; return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
  }
  function updateLoupe() {
    const sw = SWATCHES[swIdx];
    const [r, g, b] = sw.rgb;
    const [h, s, l] = rgbToHsl(sw.rgb);
    $('#loupe-swatch').style.background = sw.hex;
    const lum = relLum(sw.rgb);
    const ratio = (lum + 0.05) / (0.006 + 0.05); // contrast against #0d1016 notch glass
    const grade = ratio >= 7 ? 'AAA' : ratio >= 4.5 ? 'AA' : 'AA+';
    $('#wcag-badge').textContent = `${grade} · ${ratio.toFixed(1)}:1`;

    let out = sw.hex;
    if (cfmt === 'rgb') out = `rgb(${r}, ${g}, ${b})`;
    else if (cfmt === 'hsl') out = `hsl(${h} ${s}% ${l}%)`;
    else if (cfmt === 'oklch') out = `oklch(${(0.3 + lum * 0.65).toFixed(2)} 0.17 ${h})`;
    else if (cfmt === 'tw') out = sw.tw;
    $('#loupe-code').textContent = out;

    const offsets = harmMode === 'comp' ? [0, 180] : harmMode === 'analog' ? [-30, 0, 30] : [0, 120, 240];
    $('#harm-dots').innerHTML = offsets.map((deg) => `<span class="harm-dot" style="background:hsl(${(h + deg + 360) % 360} ${s}% ${l}%)" title="hsl(${(h + deg + 360) % 360} ${s}% ${l}%)"></span>`).join('');
  }
  updateLoupe();
  $('#loupe-swatch').addEventListener('click', () => { swIdx = (swIdx + 1) % SWATCHES.length; updateLoupe(); });
  $$('[data-cfmt]').forEach((b) => b.addEventListener('click', () => {
    cfmt = b.dataset.cfmt;
    $$('[data-cfmt]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    updateLoupe();
  }));
  $$('[data-harm]').forEach((b) => b.addEventListener('click', () => {
    harmMode = b.dataset.harm;
    $$('[data-harm]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    updateLoupe();
  }));

  // ---------- 19. Real Screenshot Gallery Filters + Keyboard Lightbox ----------
  const shotCards = $$('.shot-card');
  let activeShots = shotCards.slice();
  let lbIdx = 0;
  const lightbox = $('#lightbox'), lbImg = $('#lb-img'), lbTitle = $('#lb-title'), lbDesc = $('#lb-desc');

  $$('[data-gfilter]').forEach((btn) => btn.addEventListener('click', () => {
    const f = btn.dataset.gfilter;
    $$('[data-gfilter]').forEach((x) => x.setAttribute('aria-pressed', String(x === btn)));
    $('#gal-grid').classList.toggle('filtered', f !== 'all');
    activeShots = [];
    shotCards.forEach((c) => {
      const show = f === 'all' || c.dataset.cat === f;
      c.hidden = !show;
      if (show) activeShots.push(c);
    });
  }));

  function openLb(i) {
    lbIdx = (i + activeShots.length) % activeShots.length;
    const c = activeShots[lbIdx];
    lbImg.src = c.dataset.src;
    lbImg.alt = c.dataset.title;
    lbTitle.textContent = c.dataset.title;
    lbDesc.textContent = c.dataset.desc;
    lightbox.hidden = false;
  }
  function closeLb() { lightbox.hidden = true; }
  shotCards.forEach((c) => c.addEventListener('click', () => openLb(activeShots.indexOf(c))));
  $('#lb-prev').addEventListener('click', () => openLb(lbIdx - 1));
  $('#lb-next').addEventListener('click', () => openLb(lbIdx + 1));
  $('#lb-close').addEventListener('click', closeLb);
  lightbox.addEventListener('click', (e) => { if (e.target === lightbox) closeLb(); });
  document.addEventListener('keydown', (e) => {
    if (lightbox.hidden) return;
    if (e.key === 'Escape') closeLb();
    else if (e.key === 'ArrowLeft') openLb(lbIdx - 1);
    else if (e.key === 'ArrowRight') openLb(lbIdx + 1);
  });

  // ---------- 20. Copy Build Command ----------
  $('#copy-cmd-btn').addEventListener('click', async () => {
    try { await navigator.clipboard.writeText('git clone https://github.com/Apexures/xure; cd xure; cargo build --release'); } catch {}
    $('#copy-cmd-btn').textContent = I18N[lang].dl_copied;
    setTimeout(() => { $('#copy-cmd-btn').textContent = I18N[lang].dl_copy; }, 1600);
  });

  // ---------- 21. Clock & Main Animation Loop ----------
  const clockEl = $('#film-clock');
  const tickClock = () => {
    const d = new Date();
    clockEl.textContent = `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
  };
  tickClock(); setInterval(tickClock, 15000);

  let labVisible = true, vizVisible = true;
  new IntersectionObserver((e) => { labVisible = e[0].isIntersecting; }, { threshold: 0 }).observe($('#bot-stage'));
  new IntersectionObserver((e) => { vizVisible = e[0].isIntersecting; }, { threshold: 0 }).observe($('#card-viz-canvas'));

  const filmVizCanvas = $('#film-viz-canvas');
  const cardVizCanvas = $('#card-viz-canvas');
  let lastTs = performance.now();

  function frame(ts) {
    const dt = Math.min(0.05, Math.max(0.001, (ts - lastTs) / 1000));
    lastTs = ts;
    shakeEnergy *= 0.90;
    botState.bongoPulse *= 0.88;

    const sy = window.scrollY;
    nav.classList.toggle('solid', sy > 36);
    const maxS = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    progressBar.style.transform = `scaleX(${Math.min(1, sy / maxS)})`;

    if (fstory && !reduced && window.innerWidth > 760) {
      const r = fstory.getBoundingClientRect();
      const span = Math.max(1, fstory.offsetHeight - window.innerHeight);
      const p = Math.max(0, Math.min(1, -r.top / span));
      if (manualCh >= 0 && Math.abs(sy - manualScrollY) > 60) manualCh = -1;
      if (manualCh < 0 && r.top <= window.innerHeight * 0.65 && r.bottom >= 0) {
        setChapter(Math.min(CHAPTERS.length - 1, Math.floor(p * CHAPTERS.length)));
      }
      $('#fm-b0').style.transform = `translate3d(${Math.sin(p * Math.PI * 2) * 32}px, ${p * 30}px, 0)`;
      $('#fm-b1').style.transform = `translate3d(${Math.cos(p * Math.PI * 2) * 28}px, ${-p * 24}px, 0)`;
    }

    syncNotchPaths(sw.step(dt), sh.step(dt), sr.step(dt));

    if (heroVisible) drawAurora(ts);

    renderIntegratedFace(navBotCanvas, ts, { mini: true });
    if (heroVisible) renderIntegratedFace(heroBotCanvas, ts);
    if (activeCh === 0) renderIntegratedFace(filmBotCanvas, ts, { mini: true });
    if (labVisible) renderIntegratedFace(labBotCanvas, ts);

    if (activeCh === 1) {
      drawViz(filmVizCanvas, curViz, ts);
      drawWave();
    }
    if (vizVisible) drawViz(cardVizCanvas, cardViz, ts);

    if (!reduced) requestAnimationFrame(frame);
  }

  repaintAllMascots();
  drawWave();
  drawAurora(performance.now());
  fmGooPill.setAttribute('opacity', '1');
  if (reduced) {
    syncNotchPaths(CHAPTERS[0].w, CHAPTERS[0].h, CHAPTERS[0].r);
    drawViz(filmVizCanvas, curViz, 0);
    drawViz(cardVizCanvas, cardViz, 0);
  } else {
    requestAnimationFrame(frame);
  }
})();
