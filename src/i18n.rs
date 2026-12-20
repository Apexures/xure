use crate::config::Language;

/// Complete, consistent UI copy dictionary — zero mixed-language leaks.
#[derive(Debug, Clone, Copy)]
pub struct Strings {
    pub id: bool,
}

impl Strings {
    pub fn of(lang: Language) -> Self {
        Self {
            id: lang == Language::Id,
        }
    }

    // Navigation Tabs (5 clean tabs inside Notch)
    pub fn tab_media(&self) -> &'static str { if self.id { "Media" } else { "Media" } }
    pub fn tab_widgets(&self) -> &'static str { if self.id { "Widget" } else { "Widgets" } }
    pub fn tab_focus(&self) -> &'static str { if self.id { "Fokus" } else { "Focus" } }
    pub fn tab_shelf(&self) -> &'static str { if self.id { "Rak" } else { "Tray" } }
    pub fn tab_quick(&self) -> &'static str { if self.id { "Cepat" } else { "Quick" } }
    pub fn tab_control(&self) -> &'static str { if self.id { "Kontrol" } else { "Control" } }

    // Media & Lyrics
    pub fn nothing_playing(&self) -> &'static str {
        if self.id { "Tidak ada media diputar" } else { "Nothing playing" }
    }
    pub fn play_hint(&self) -> &'static str {
        if self.id { "Putar Spotify, YouTube, dll." } else { "Play Spotify, YouTube, or any app" }
    }
    pub fn lyrics_btn(&self) -> &'static str { if self.id { "Lirik" } else { "Lyrics" } }
    pub fn glance_btn(&self) -> &'static str { if self.id { "Ringkas" } else { "Glance" } }
    pub fn live_lyrics_badge(&self) -> &'static str { if self.id { "LIRIK LIVE" } else { "LIVE LYRICS" } }
    pub fn plain_lyrics_badge(&self) -> &'static str { if self.id { "LIRIK TEKS (MANUAL)" } else { "PLAIN LYRICS" } }
    pub fn fetching_lyrics(&self) -> &'static str {
        if self.id { "Mencari lirik tersinkronisasi..." } else { "Searching synced lyrics..." }
    }
    pub fn waiting_lyrics(&self) -> &'static str {
        if self.id { "Lirik akan muncul otomatis saat lagu diputar" } else { "Synced lyrics appear automatically while playing" }
    }
    pub fn no_lyrics_found(&self) -> &'static str {
        if self.id { "Lirik belum tersedia untuk lagu ini" } else { "No lyrics available for this track" }
    }
    pub fn lyrics_offline(&self) -> &'static str {
        if self.id { "Lirik tidak dapat dimuat (offline)" } else { "Unable to fetch lyrics (offline)" }
    }

    // Widgets & Headers
    pub fn prayer_title(&self) -> &'static str { if self.id { "Waktu Sholat" } else { "Prayer Times" } }
    pub fn next_in(&self) -> &'static str { if self.id { "dalam" } else { "in" } }
    pub fn battery_title(&self) -> &'static str { if self.id { "Baterai & Daya" } else { "Battery & Power" } }
    pub fn ac_desktop(&self) -> &'static str { if self.id { "Listrik AC (Desktop)" } else { "Desktop AC Power" } }
    pub fn charging(&self) -> &'static str { if self.id { "Mengisi daya" } else { "Charging" } }
    pub fn on_battery(&self) -> &'static str { if self.id { "Menggunakan baterai" } else { "On battery" } }
    pub fn power_healthy(&self) -> &'static str { if self.id { "Daya stabil" } else { "Power nominal" } }
    pub fn remaining(&self) -> &'static str { if self.id { "tersisa" } else { "remaining" } }
    pub fn focus_today(&self) -> &'static str { if self.id { "Fokus Hari Ini" } else { "Focus Today" } }
    pub fn sessions_done(&self) -> &'static str { if self.id { "sesi selesai hari ini" } else { "sessions completed today" } }
    pub fn this_week(&self) -> &'static str { if self.id { "Minggu Ini" } else { "This Week" } }
    pub fn countdown_title(&self) -> &'static str { if self.id { "Hitung Mundur" } else { "Countdown" } }
    pub fn days_to(&self) -> &'static str { if self.id { "hari menuju" } else { "days to" } }
    pub fn world_clock(&self) -> &'static str { if self.id { "Jam Dunia" } else { "World Clock" } }
    pub fn moon_title(&self) -> &'static str { if self.id { "Fase Bulan" } else { "Moon Phase" } }
    pub fn illuminated(&self) -> &'static str { if self.id { "terang" } else { "lit" } }
    pub fn full_moon_in(&self) -> &'static str { if self.id { "Purnama dalam" } else { "Full moon in" } }
    pub fn days_short(&self) -> &'static str { if self.id { "hari" } else { "d" } }
    pub fn system_perf(&self) -> &'static str { if self.id { "Performa Sistem" } else { "System Monitor" } }
    pub fn exchange_rates(&self) -> &'static str { if self.id { "Kurs Langsung" } else { "Live Exchange Rates" } }

    pub fn widget_page_label(&self, idx: usize) -> &'static str {
        if self.id {
            match idx {
                0 => "Harian",
                1 => "Waktu & Fokus",
                _ => "Kurs & Langit",
            }
        } else {
            match idx {
                0 => "Daily",
                1 => "Time & Focus",
                _ => "Rates & Sky",
            }
        }
    }
    pub fn bt_devices_title(&self) -> &'static str {
        if self.id { "Perangkat Bluetooth" } else { "Bluetooth Devices" }
    }
    pub fn bt_none_connected(&self) -> &'static str {
        if self.id { "Tidak ada TWS / perangkat baterai terhubung" } else { "No battery-reporting BT devices connected" }
    }
    pub fn open_control(&self) -> &'static str {
        if self.id { "Buka Kontrol" } else { "Open Control" }
    }

    pub fn weather_condition(&self, code: &str) -> &'static str {
        let base = code.split('_').next().unwrap_or(code);
        if self.id {
            match base {
                "clearsky" => "Cerah",
                "fair" => "Cerah Berawan",
                "partlycloudy" => "Berawan Sebagian",
                "cloudy" => "Berawan",
                "fog" => "Berkabut",
                "lightrain" | "lightrainshowers" => "Hujan Ringan",
                "rain" | "rainshowers" => "Hujan",
                "heavyrain" | "heavyrainshowers" => "Hujan Lebat",
                "rainandthunder" | "heavyrainandthunder" | "lightrainshowersandthunder" => "Hujan Petir",
                "snow" | "lightsnow" | "heavysnow" => "Salju",
                _ => "Berawan",
            }
        } else {
            match base {
                "clearsky" => "Clear sky",
                "fair" => "Mostly clear",
                "partlycloudy" => "Partly cloudy",
                "cloudy" => "Cloudy",
                "fog" => "Foggy",
                "lightrain" | "lightrainshowers" => "Light rain",
                "rain" | "rainshowers" => "Rain",
                "heavyrain" | "heavyrainshowers" => "Heavy rain",
                "rainandthunder" | "heavyrainandthunder" | "lightrainshowersandthunder" => "Thunderstorm",
                "snow" | "lightsnow" | "heavysnow" => "Snow",
                _ => "Cloudy",
            }
        }
    }

    pub fn moon_phase_name(&self, idx: u8) -> &'static str {
        if self.id {
            match idx {
                0 => "Bulan Baru",
                1 => "Sabit Awal",
                2 => "Kuartal Awal",
                3 => "Cembung Awal",
                4 => "Bulan Purnama",
                5 => "Cembung Akhir",
                6 => "Kuartal Akhir",
                _ => "Sabit Akhir",
            }
        } else {
            match idx {
                0 => "New Moon",
                1 => "Waxing Crescent",
                2 => "First Quarter",
                3 => "Waxing Gibbous",
                4 => "Full Moon",
                5 => "Waning Gibbous",
                6 => "Last Quarter",
                _ => "Waning Crescent",
            }
        }
    }

    // Productivity (Focus Tab)
    pub fn tasks_title(&self) -> &'static str { if self.id { "Tugas" } else { "Tasks" } }
    pub fn add_task_placeholder(&self) -> &'static str {
        if self.id { "+ Tambah tugas baru..." } else { "+ Add a new task..." }
    }
    pub fn type_task_hint(&self) -> &'static str {
        if self.id { "Ketik tugas lalu tekan Enter" } else { "Type task and press Enter" }
    }
    pub fn pomo_focus(&self) -> &'static str { if self.id { "Fokus" } else { "Focus" } }
    pub fn pomo_short(&self) -> &'static str { if self.id { "Rehat" } else { "Short" } }
    pub fn pomo_long(&self) -> &'static str { if self.id { "Panjang" } else { "Long" } }
    pub fn start(&self) -> &'static str { if self.id { "Mulai" } else { "Start" } }
    pub fn pause(&self) -> &'static str { if self.id { "Jeda" } else { "Pause" } }

    // Tray / File Shelf + Clipboard + Quick Note
    pub fn shelf_title(&self) -> &'static str { if self.id { "Rak Berkas" } else { "File Tray" } }
    pub fn shelf_empty(&self) -> &'static str {
        if self.id { "Seret berkas dari Explorer ke sini\nuntuk disimpan atau diseret keluar" } else { "Drop files from Explorer here\nto stash or drag out anywhere" }
    }
    pub fn drag_out(&self) -> &'static str { if self.id { "Seret" } else { "Drag" } }
    pub fn clipboard_title(&self) -> &'static str { if self.id { "Riwayat Papan Klip" } else { "Clipboard History" } }
    pub fn clipboard_empty(&self) -> &'static str {
        if self.id { "Salin teks apa pun (Ctrl+C)\nagar otomatis tersimpan di sini" } else { "Copy any text (Ctrl+C)\nto save it automatically here" }
    }
    pub fn notes_title(&self) -> &'static str { if self.id { "Catatan Cepat" } else { "Quick Note" } }
    pub fn note_placeholder(&self) -> &'static str {
        if self.id { "Klik untuk menulis catatan singkat..." } else { "Click to jot down a quick note..." }
    }
    pub fn clear(&self) -> &'static str { if self.id { "Hapus" } else { "Clear" } }
    pub fn copy(&self) -> &'static str { if self.id { "Salin" } else { "Copy" } }
    pub fn copied(&self) -> &'static str { if self.id { "Disalin!" } else { "Copied!" } }

    // Quick Tools (Spotlight + Offline Math + Free Translate + Currency — 100% Free, Zero API Keys!)
    pub fn quick_search_mode(&self) -> &'static str { if self.id { "Cari & Hitung" } else { "Quick & Math" } }
    pub fn quick_translate_mode(&self) -> &'static str { if self.id { "Terjemah" } else { "Translate" } }
    pub fn quick_fx_mode(&self) -> &'static str { if self.id { "Kurs" } else { "Currency" } }
    pub fn quick_run(&self) -> &'static str { if self.id { "Jalan" } else { "Run" } }
    pub fn quick_translating(&self) -> &'static str { if self.id { "Menerjemahkan..." } else { "Translating..." } }
    pub fn translate_placeholder(&self) -> &'static str {
        if self.id { "Ketik atau Ctrl+V teks untuk diterjemahkan lalu Enter..." } else { "Type or Ctrl+V text to translate, then press Enter..." }
    }
    pub fn quick_ready_hint(&self) -> &'static str {
        if self.id { "100% gratis & tanpa API Key! Cari aplikasi Windows, hitung cepat (125*4=), kurs (100 usd ke idr), atau ketik > untuk perintah instan:" }
        else { "100% free & zero API keys! Launch Windows apps, calculate (125*4=), convert (100 usd to idr), or type > for instant commands:" }
    }
    pub fn translate_ready_hint(&self) -> &'static str {
        if self.id { "Terjemahan gratis langsung aktif! Ketik atau tempel (Ctrl+V) teks lalu tekan Enter." }
        else { "Free instant translation ready! Type or paste (Ctrl+V) text, then press Enter." }
    }
    pub fn fx_hint(&self) -> &'static str {
        if self.id { "Pilih nominal cepat atau ketik angka langsung" } else { "Pick a quick amount or type directly" }
    }

    // Control Center
    pub fn volume(&self) -> &'static str { if self.id { "Volume" } else { "Volume" } }
    pub fn brightness(&self) -> &'static str { if self.id { "Kecerahan" } else { "Brightness" } }
    pub fn wifi(&self) -> &'static str { "Wi-Fi" }
    pub fn bluetooth(&self) -> &'static str { "Bluetooth" }
    pub fn keep_awake(&self) -> &'static str { if self.id { "Anti-Tidur" } else { "Keep Awake" } }
    pub fn lock_pc(&self) -> &'static str { if self.id { "Kunci PC" } else { "Lock PC" } }
    pub fn sleep_pc(&self) -> &'static str { if self.id { "Tidur" } else { "Sleep" } }
    pub fn tool_ocr(&self) -> &'static str { if self.id { "Smart OCR Offline" } else { "Smart Offline OCR" } }
    pub fn tool_snip(&self) -> &'static str { if self.id { "Tangkapan Layar" } else { "Screen Snip" } }
    pub fn tool_color(&self) -> &'static str { if self.id { "Ambil Warna (Loupe)" } else { "Color Picker Loupe" } }

    // Dedicated Settings Window (4 focused sections — zero Dock, zero paid AI!)
    pub fn settings_window_title(&self) -> &'static str { if self.id { "Pengaturan Xure" } else { "Xure Settings" } }
    pub fn sec_appearance(&self) -> &'static str { if self.id { "Tampilan" } else { "Appearance" } }
    #[allow(dead_code)]
    pub fn sec_behavior(&self) -> &'static str { if self.id { "Perilaku" } else { "Behavior" } }
    #[allow(dead_code)]
    pub fn sec_location(&self) -> &'static str { if self.id { "Lokasi & Ibadah" } else { "Location & Prayer" } }
    pub fn sec_shortcuts(&self) -> &'static str { if self.id { "Pintasan" } else { "Shortcuts" } }

    pub fn set_theme(&self) -> &'static str { if self.id { "Gaya Material" } else { "Material Style" } }
    pub fn set_theme_desc(&self) -> &'static str {
        if self.id { "Liquid Glass memburamkan wallpaper asli secara tajam di balik notch" }
        else { "Liquid Glass blurs your live wallpaper cleanly behind the notch" }
    }
    pub fn set_language(&self) -> &'static str { if self.id { "Bahasa Antarmuka" } else { "Interface Language" } }
    pub fn set_language_desc(&self) -> &'static str {
        if self.id { "Ubah seluruh teks aplikasi ke Bahasa Indonesia atau English" }
        else { "Switch all application text between Indonesian and English" }
    }
    pub fn set_accent(&self) -> &'static str { if self.id { "Warna Aksen" } else { "Accent Color" } }
    pub fn set_accent_desc(&self) -> &'static str {
        if self.id { "Pilih warna aksen atau Auto (Chameleon) mengikuti wallpaper" }
        else { "Pick an accent color or Auto (Chameleon) synced to your wallpaper" }
    }
    pub fn set_bot_style(&self) -> &'static str { if self.id { "Gaya Xure Bot" } else { "Xure Bot Style" } }
    pub fn set_bot_style_desc(&self) -> &'static str {
        if self.id { "Pilih aura warna orb & bentuk mata maskot (Pil, Bulat, Visor)" }
        else { "Choose bot orb aura color & eye shape (Pill, Round, Visor)" }
    }
    pub fn eye_pill(&self) -> &'static str { if self.id { "Pil" } else { "Pill" } }
    pub fn eye_round(&self) -> &'static str { if self.id { "Bulat" } else { "Round" } }
    pub fn eye_visor(&self) -> &'static str { "Visor" }
    pub fn ambient_label(&self, mode: crate::system::ambient::AmbientSound) -> &'static str {
        use crate::system::ambient::AmbientSound;
        if self.id {
            match mode {
                AmbientSound::Off => "Suara: Mati",
                AmbientSound::Rain => "Hujan",
                AmbientSound::BrownNoise => "Brown Noise",
                AmbientSound::Ocean => "Ombak",
            }
        } else {
            match mode {
                AmbientSound::Off => "Sound: Off",
                AmbientSound::Rain => "Rain",
                AmbientSound::BrownNoise => "Brown Noise",
                AmbientSound::Ocean => "Ocean",
            }
        }
    }
    pub fn toast_charging(&self) -> &'static str { if self.id { "Pengisi Daya Terhubung" } else { "Charger Connected" } }
    pub fn toast_unplugged(&self) -> &'static str { if self.id { "Mode Baterai" } else { "On Battery Power" } }
    pub fn toast_low_battery(&self) -> &'static str { if self.id { "Baterai Lemah" } else { "Low Battery" } }
    pub fn toast_awake_on(&self) -> &'static str { if self.id { "Layar dijaga tetap menyala" } else { "Screen will stay awake" } }
    pub fn toast_awake_off(&self) -> &'static str { if self.id { "Mode tidur normal aktif kembali" } else { "Normal sleep schedule restored" } }
    pub fn quick_timer(&self) -> &'static str { if self.id { "Timer Cepat" } else { "Quick Timer" } }
    pub fn toast_timer_done(&self) -> &'static str { if self.id { "Timer Selesai!" } else { "Timer Finished!" } }
    pub fn bt_connected(&self) -> &'static str { if self.id { "Bluetooth Terhubung" } else { "Bluetooth Connected" } }
    pub fn on_word(&self) -> &'static str { if self.id { "AKTIF" } else { "ON" } }
    pub fn off_word(&self) -> &'static str { if self.id { "MATI" } else { "OFF" } }
    pub fn mirror_btn(&self) -> &'static str { if self.id { "Cermin" } else { "Mirror" } }
    pub fn hourly_title(&self) -> &'static str { if self.id { "Prakiraan 6 Jam" } else { "6-Hour Forecast" } }
    pub fn qr_title(&self) -> &'static str { if self.id { "Pindai QR dengan HP" } else { "Scan QR with Phone" } }
    pub fn converted_toast(&self) -> &'static str { if self.id { "Gambar Dikonversi" } else { "Image Converted" } }
    pub fn spotlight_hint(&self) -> &'static str {
        if self.id { "Cari aplikasi, >perintah, hitung (125*4=), atau kurs (100 usd ke idr)..." }
        else { "Search apps, >commands, math (125*4=), or currency (100 usd to idr)..." }
    }
    pub fn set_follow_monitor(&self) -> &'static str {
        if self.id { "Ikuti Monitor Aktif (Multi-Monitor)" } else { "Follow Active Monitor" }
    }
    pub fn set_follow_monitor_desc(&self) -> &'static str {
        if self.id { "Pindahkan notch otomatis ke layar tempat kursor berada saat tertutup" }
        else { "Automatically move the notch to whichever display holds your cursor" }
    }
    pub fn set_auto_lyrics(&self) -> &'static str {
        if self.id { "Lirik Otomatis di Notch" } else { "Auto Lyrics on Notch" }
    }
    pub fn set_auto_lyrics_desc(&self) -> &'static str {
        if self.id { "Tampilkan lirik tersinkronisasi otomatis saat lagu diputar (termasuk saat tertutup)" }
        else { "Auto-show synced lyrics while music plays, including on collapsed Notch" }
    }
    pub fn set_notch_size(&self) -> &'static str {
        if self.id { "Ukuran Notch" } else { "Notch Size" }
    }
    pub fn set_notch_size_desc(&self) -> &'static str {
        if self.id { "Atur tinggi & skala kapsul Notch (Kecil agar tidak menutupi tab browser)" }
        else { "Adjust collapsed Notch height & scale (Small avoids overlapping tabs)" }
    }
    pub fn set_notch_pos(&self) -> &'static str {
        if self.id { "Posisi Notch" } else { "Notch Position" }
    }
    pub fn set_notch_pos_desc(&self) -> &'static str {
        if self.id { "Geser ke Kiri, Tengah, atau Kanan · Tahan Alt / Klik Kanan untuk tembus klik" }
        else { "Align Left, Center, or Right · Hold Alt / Right-click for instant click-through" }
    }
    pub fn pos_left(&self) -> &'static str { if self.id { "Kiri" } else { "Left" } }
    pub fn pos_center(&self) -> &'static str { if self.id { "Tengah" } else { "Center" } }
    pub fn pos_right(&self) -> &'static str { if self.id { "Kanan" } else { "Right" } }
    pub fn set_auto_hide_strip(&self) -> &'static str {
        if self.id { "Auto-Hide Garis Tipis Saat Idle" } else { "Auto-Hide to Thin Line When Idle" }
    }
    pub fn set_auto_hide_strip_desc(&self) -> &'static str {
        if self.id { "Ciutkan Notch jadi garis tipis di tepi atas saat idle, muncul lagi saat disentuh kursor" }
        else { "Shrink Notch to a thin top-edge line when idle, revealing when cursor touches top edge" }
    }
    pub fn set_open_mode(&self) -> &'static str { if self.id { "Cara Membuka Notch" } else { "Notch Trigger Mode" } }
    pub fn set_open_mode_desc(&self) -> &'static str {
        if self.id { "Buka otomatis saat hover atau hanya saat diklik" }
        else { "Expand smoothly on hover or only when clicked" }
    }
    pub fn mode_hover(&self) -> &'static str { if self.id { "Hover" } else { "Hover" } }
    pub fn mode_click(&self) -> &'static str { if self.id { "Klik" } else { "Click" } }
    pub fn set_fullscreen_hide(&self) -> &'static str { if self.id { "Sembunyikan Saat Layar Penuh" } else { "Auto-Hide in Fullscreen" } }
    pub fn set_fullscreen_hide_desc(&self) -> &'static str {
        if self.id { "Otomatis menyembunyikan notch saat game, video, atau presentasi aktif" }
        else { "Automatically hide the notch during fullscreen games, videos, or slides" }
    }
    pub fn set_idle_eyes(&self) -> &'static str { if self.id { "Maskot Xure Bot" } else { "Xure Bot Mascot" } }
    pub fn set_idle_eyes_desc(&self) -> &'static str {
        if self.id { "Orb bot bercahaya dengan mata pil putih yang mengikuti kursor & bereaksi" }
        else { "Luminous bot orb with pill eyes that track your cursor, blink, & react" }
    }
    pub fn set_autostart(&self) -> &'static str { if self.id { "Jalankan Saat Windows Menyala" } else { "Launch at Startup" } }
    pub fn set_autostart_desc(&self) -> &'static str {
        if self.id { "Buka Xure otomatis di latar belakang setiap login Windows" }
        else { "Start Xure automatically in the background when signing in" }
    }
    pub fn size_small(&self) -> &'static str { if self.id { "Kecil" } else { "Small" } }
    pub fn size_medium(&self) -> &'static str { if self.id { "Sedang" } else { "Medium" } }
    pub fn size_large(&self) -> &'static str { if self.id { "Besar" } else { "Large" } }
    pub fn set_city(&self) -> &'static str { if self.id { "Kota (Cuaca & Sholat)" } else { "City (Weather & Prayer)" } }
    pub fn set_city_desc(&self) -> &'static str {
        if self.id { "Koordinat untuk prakiraan cuaca MET Norway dan jadwal sholat offline" }
        else { "Coordinates used for MET Norway weather and offline prayer calculation" }
    }
    pub fn set_prayer_method(&self) -> &'static str { if self.id { "Metode Hisab Sholat" } else { "Prayer Calculation Method" } }
    pub fn set_prayer_method_desc(&self) -> &'static str {
        if self.id { "Standar sudut fajar & isya (Kemenag RI, MWL, ISNA, Umm al-Qura, Mesir)" }
        else { "Fajr & Isha angle convention (Kemenag RI, MWL, ISNA, Umm al-Qura, Egypt)" }
    }
    pub fn set_prayer_sound(&self) -> &'static str { if self.id { "Suara Pengingat Sholat" } else { "Prayer Time Chime" } }
    pub fn set_prayer_sound_desc(&self) -> &'static str {
        if self.id { "Bunyikan notifikasi lembut saat waktu sholat tiba" }
        else { "Play a gentle notification chime when prayer time arrives" }
    }
    pub fn shortcuts_heading(&self) -> &'static str { if self.id { "Pintasan Keyboard Global" } else { "Global Keyboard Shortcuts" } }
    pub fn tips_heading(&self) -> &'static str { if self.id { "Tips Cepat Anti-Halang Tab" } else { "Quick Tab-Friendly Tips" } }
    pub fn tips_body(&self) -> &'static str {
        if self.id { "Tahan Alt atau Klik Kanan pada Notch tertutup agar langsung tembus klik ke tab browser. Scroll pada Notch tertutup mengatur Volume (Shift+Scroll = Kecerahan)." }
        else { "Hold Alt or Right-Click the collapsed Notch for instant click-through to browser tabs. Scroll on collapsed Notch adjusts Volume (Shift+Scroll = Brightness)." }
    }

    // Theme & Silhouette Labels
    pub fn theme_auto(&self) -> &'static str { if self.id { "Otomatis OS" } else { "Auto OS" } }
    pub fn theme_liquid(&self) -> &'static str { if self.id { "Liquid Glass" } else { "Liquid Glass" } }
    pub fn theme_obsidian(&self) -> &'static str { if self.id { "Obsidian" } else { "Obsidian" } }
    pub fn theme_light(&self) -> &'static str { if self.id { "Kaca Terang" } else { "Crystal Light" } }
    pub fn set_notch_style(&self) -> &'static str { if self.id { "Bentuk Siluet Notch" } else { "Notch Silhouette" } }
    pub fn set_notch_style_desc(&self) -> &'static str {
        if self.id { "Pilih Notch Klasik, Dynamic Island Melayang, Cyber HUD, atau Minimal Edge" }
        else { "Choose Classic Notch, Floating Dynamic Island, Cyber HUD, or Minimal Edge" }
    }
    pub fn style_notch(&self) -> &'static str { if self.id { "Notch Klasik" } else { "Classic Notch" } }
    pub fn style_island(&self) -> &'static str { if self.id { "Pulau Melayang" } else { "Floating Island" } }
    pub fn style_cyber(&self) -> &'static str { "Cyber HUD" }
    pub fn style_edge(&self) -> &'static str { if self.id { "Tepi Laser" } else { "Minimal Edge" } }
    pub fn set_split_island(&self) -> &'static str { if self.id { "Kapsul Terbelah (Dual-Pill)" } else { "Split Dual-Pill Island" } }
    pub fn set_split_island_desc(&self) -> &'static str {
        if self.id { "Munculkan gelembung pendamping saat Musik & Timer aktif bersamaan" }
        else { "Spawn a companion live-activity bubble when Music & Timer run together" }
    }
    pub fn set_adaptive_morph(&self) -> &'static str { if self.id { "Ukuran Adaptif per Tab" } else { "Adaptive Per-Tab Morphing" } }
    pub fn set_adaptive_morph_desc(&self) -> &'static str {
        if self.id { "Ubah proporsi lebar & tinggi kapsul secara elastis sesuai tab aktif" }
        else { "Organically morph capsule width & height to fit each active tab" }
    }
    pub fn set_iridescent_rim(&self) -> &'static str { if self.id { "Cahaya Tepi Aurora & Spotlight" } else { "Aurora Rim & Cursor Spotlight" } }
    pub fn set_iridescent_rim_desc(&self) -> &'static str {
        if self.id { "Pendaran tepi iridescent & sorotan kaca mengikuti gerakan kursor" }
        else { "Iridescent edge shimmer & Fluent glass spotlight tracking your cursor" }
    }
    pub fn set_bot_accessories(&self) -> &'static str { if self.id { "Aksesoris & Bass-Sync Xure Bot" } else { "Xure Bot Accessories & Bass-Sync" } }
    pub fn set_bot_accessories_desc(&self) -> &'static str {
        if self.id { "Headphone saat musik, kacamata fokus Pomodoro, partikel elus & ketukan bass" }
        else { "Headphones while grooving, focus visor in Pomodoro, pet sparkles & bass sync" }
    }
    pub fn drop_zone_title(&self) -> &'static str {
        if self.id { "Lepaskan Berkas ke Rak Xure" } else { "Drop Files into Xure Tray" }
    }
    pub fn drop_zone_sub(&self) -> &'static str {
        if self.id { "Simpan instan, konversi gambar, atau kompres ZIP" } else { "Instant stash, image convert, or ZIP archive" }
    }
    pub fn audio_output_lbl(&self) -> &'static str {
        if self.id { "Output Audio" } else { "Audio Output" }
    }
    pub fn app_mixer_lbl(&self) -> &'static str {
        if self.id { "Mixer Aplikasi" } else { "App Volume Mixer" }
    }
    pub fn pin_snip_btn(&self) -> &'static str {
        if self.id { "Tempel Layar" } else { "Pin to Screen" }
    }
    pub fn float_lyrics_btn(&self) -> &'static str {
        if self.id { "Lirik Melayang" } else { "Float Lyrics" }
    }
    pub fn zip_btn(&self) -> &'static str { "ZIP" }
    pub fn power_plan_lbl(&self) -> &'static str {
        if self.id { "Mode Daya" } else { "Power Mode" }
    }
    pub fn dimmer_lbl(&self) -> &'static str {
        if self.id { "Redup Ekstra" } else { "Extra Dimmer" }
    }

    // Toasts & Overlay
    pub fn toast_ocr_copied(&self) -> &'static str { if self.id { "Smart OCR · Teks Disalin" } else { "Smart OCR · Text Copied" } }
    pub fn toast_ocr_empty(&self) -> &'static str { if self.id { "Tidak ada teks terdeteksi." } else { "No text detected in selection." } }
    pub fn toast_snip_saved(&self) -> &'static str { if self.id { "Tangkapan Layar Disimpan" } else { "Screenshot Saved" } }
    pub fn toast_color_copied(&self) -> &'static str { if self.id { "Warna Disalin" } else { "Color Copied" } }
    pub fn toast_pomo_done(&self) -> &'static str { if self.id { "Sesi Fokus Selesai!" } else { "Focus Session Complete!" } }
    pub fn toast_break_done(&self) -> &'static str { if self.id { "Istirahat Selesai" } else { "Break Complete" } }
    pub fn overlay_ocr_hint(&self) -> &'static str {
        if self.id { "Xure Smart OCR — Seret area teks yang ingin disalin (Esc untuk batal)" }
        else { "Xure Smart OCR — Drag around text to extract offline (Esc to cancel)" }
    }
    pub fn overlay_snip_hint(&self) -> &'static str {
        if self.id { "Xure Tangkapan Layar — Seret area layar (Esc untuk batal)" }
        else { "Xure Screen Snip — Drag area to capture PNG (Esc to cancel)" }
    }

    // Settings v2 (8 sections)
    pub fn sec_motion(&self) -> &'static str { if self.id { "Animasi & Efek" } else { "Motion & FX" } }
    pub fn sec_media(&self) -> &'static str { if self.id { "Musik & Audio" } else { "Media & Audio" } }
    pub fn sec_mascot(&self) -> &'static str { if self.id { "Maskot Bot" } else { "Mascot Bot" } }
    pub fn sec_live(&self) -> &'static str { if self.id { "Live & Sistem" } else { "Live & OS" } }
    pub fn sec_tools(&self) -> &'static str { if self.id { "Alat & Layout" } else { "Tools & Layout" } }
    pub fn sec_profiles(&self) -> &'static str { if self.id { "Profil & Lokasi" } else { "Profiles & City" } }
    pub fn settings_search_ph(&self) -> &'static str {
        if self.id { "Cari pengaturan (mis. kaset, ripple, privasi)..." }
        else { "Search settings (e.g. cassette, ripple, privacy)..." }
    }
    pub fn reset_section_btn(&self) -> &'static str { if self.id { "Reset Bagian" } else { "Reset Section" } }
    pub fn reset_all_btn(&self) -> &'static str { if self.id { "Reset Semua" } else { "Reset All" } }
    pub fn export_cfg_btn(&self) -> &'static str { if self.id { "Ekspor JSON" } else { "Export JSON" } }
    pub fn import_cfg_btn(&self) -> &'static str { if self.id { "Impor JSON" } else { "Import JSON" } }
    pub fn privacy_masked_label(&self) -> &'static str {
        if self.id { "Mode Privasi Aktif (Ctrl+Alt+H)" } else { "Privacy Mode Active (Ctrl+Alt+H)" }
    }
}
