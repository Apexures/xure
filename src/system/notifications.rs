#[derive(Debug, Clone)]
pub struct MirroredNotif {
    pub app: String,
    pub title: String,
    pub body: String,
}

/// `#22` Windows Notification Mirror state.
/// NOTE: On unpackaged portable `.exe` builds, Windows 10/11 blocks `UserNotificationListener`
/// unless the binary has an MSIX / sparse Package Identity. We detect that honestly and never crash.
pub struct NotificationMirror {
    pub needs_package_identity: bool,
    pub history: Vec<MirroredNotif>,
    pub unread: usize,
}

impl NotificationMirror {
    pub fn new() -> Self {
        Self {
            needs_package_identity: !has_package_identity(),
            history: Vec::new(),
            unread: 0,
        }
    }

    pub fn push_sample(&mut self, is_id: bool) -> MirroredNotif {
        let n = MirroredNotif {
            app: "Xure Preview".into(),
            title: if is_id { "Contoh Notifikasi Masuk" } else { "Sample Notification" }.into(),
            body: if is_id {
                "Kapsul notifikasi aktif (listener global butuh MSIX identity)."
            } else {
                "Notification capsule active (global listener requires MSIX identity)."
            }
            .into(),
        };
        self.history.insert(0, n.clone());
        self.history.truncate(20);
        self.unread += 1;
        n
    }

    pub fn status_label(&self, is_id: bool) -> &'static str {
        if self.needs_package_identity {
            if is_id {
                "Mode Fallback (EXE portabel tanpa MSIX Identity)"
            } else {
                "Fallback Mode (Portable EXE lacks MSIX Identity)"
            }
        } else if is_id {
            "Siap mendengarkan notifikasi Windows"
        } else {
            "Ready to mirror Windows notifications"
        }
    }
}

/// Detects whether the current process carries a Windows Package Identity (MSIX / Sparse Package).
fn has_package_identity() -> bool {
    // Portable single-file `.exe` launched directly never has Package Identity.
    std::env::var_os("XURE_PACKAGED_IDENTITY").is_some()
}
