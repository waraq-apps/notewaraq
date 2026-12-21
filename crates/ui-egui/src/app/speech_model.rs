//! The speech model is not in the download: it is fetched once, when the user asks, into the
//! `voice` folder beside the program, and used only if its SHA-256 matches.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod desktop {
    use std::io::{Read, Write};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    /// whisper.cpp's quantized multilingual base model, at the revision the packaging pins.
    const URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base-q5_1.bin";
    const SHA256: &str = "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898";
    const NAME: &str = "ggml-base-q5_1.bin";
    const BYTES: u64 = 59_707_625;

    #[derive(Clone)]
    enum State {
        Idle,
        Running(u64),
        Failed(String),
    }

    static STATE: Mutex<State> = Mutex::new(State::Idle);

    fn state() -> State {
        STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    fn set(next: State) {
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = next;
    }

    /// Where the model goes, when this copy has the recognizer but not the model yet.
    fn missing_model(exe: &Path) -> Option<PathBuf> {
        let voice = exe.parent()?.join("voice");
        let program = voice.join(format!("whisper-cli{}", std::env::consts::EXE_SUFFIX));
        let model = voice.join(NAME);
        (program.is_file() && !model.is_file()).then_some(model)
    }

    /// Copies `source` into `target` through a `.part` file, keeping it only when the digest matches.
    fn save_checked(mut source: impl Read, target: &Path, sha256: &str, mut progress: impl FnMut(u64)) -> Result<(), String> {
        let part = target.with_extension("part");
        let copied = (|| -> std::io::Result<u64> {
            let mut file = std::fs::File::create(&part)?;
            let mut buffer = vec![0u8; 64 * 1024];
            let mut done = 0u64;
            loop {
                let n = source.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                file.write_all(buffer.get(..n).unwrap_or_default())?;
                done += n as u64;
                // Nothing larger than the model is accepted.
                if done > 2 * BYTES {
                    return Err(std::io::Error::other("the file is larger than the speech model"));
                }
                progress(done);
            }
            file.sync_all()?;
            Ok(done)
        })();
        let checked = copied.and_then(|_| crate::update::sha256_file(&part)).map_err(|e| e.to_string()).and_then(|found| {
            if found == sha256 { Ok(()) } else { Err("the downloaded file does not match its checksum".to_owned()) }
        });
        match checked {
            Ok(()) => std::fs::rename(&part, target).map_err(|e| e.to_string()),
            Err(error) => {
                let _ = std::fs::remove_file(&part);
                Err(error)
            }
        }
    }

    fn download(target: &Path, ctx: &egui::Context) -> Result<(), String> {
        let config = ureq::Agent::config_builder()
            .user_agent(format!("NoteWaraq/{}", crate::backstage::VERSION))
            .timeout_connect(Some(std::time::Duration::from_secs(15)))
            .timeout_recv_response(Some(std::time::Duration::from_secs(30)))
            .tls_config(ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
            .build();
        let response = ureq::Agent::new_with_config(config).get(URL).call().map_err(|e| e.to_string())?;
        let mut shown = u64::MAX;
        save_checked(response.into_body().into_reader(), target, SHA256, |done| {
            let percent = (done * 100 / BYTES).min(100);
            if percent != shown {
                shown = percent;
                set(State::Running(percent));
                ctx.request_repaint();
            }
        })
    }

    pub fn offer(ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(target) = std::env::current_exe().ok().and_then(|exe| missing_model(&exe)) else {
            return;
        };
        let state = state();
        if let State::Running(percent) = state {
            let text = crate::i18n::format_message_id("transcribe.model_downloading", &[("percent", &percent.to_string())]);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(text);
            });
            return;
        }
        if let State::Failed(error) = state {
            ui.label(crate::i18n::format_message_id("transcribe.model_failed", &[("error", &error)]));
        }
        if ui.button(crate::tl_id!("transcribe.model_download")).clicked() {
            set(State::Running(0));
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let result = download(&target, &ctx);
                set(result.map_or_else(State::Failed, |()| State::Idle));
                ctx.request_repaint();
            });
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_model_is_kept_only_when_its_checksum_matches() {
            let t = notewaraq_store::testing::TempDir::new("speech-model");
            let target = t.path().join(NAME);
            // SHA-256 of "abc".
            let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
            assert!(save_checked(&b"abd"[..], &target, abc, |_| {}).is_err());
            assert!(!target.exists() && !target.with_extension("part").exists());
            save_checked(&b"abc"[..], &target, abc, |_| {}).expect("kept");
            assert_eq!(std::fs::read(&target).expect("model"), b"abc");
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use desktop::offer;

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
pub fn offer(_ui: &mut egui::Ui, _ctx: &egui::Context) {}
