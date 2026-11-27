//! Things the WebView's browser engine can do for us.
use dioxus::prelude::*;

pub struct Spoken {
    /// False when voices are listed but none is Vietnamese (the engine then reads with another voice).
    pub vietnamese_voice: bool,
    /// False when the engine never started speaking.
    pub started: bool,
}

/// iOS only lets the first `speak()` happen inside a touch, so speak a silent word on the first touch of the page.
pub fn unlock_speech() {
    document::eval(
        r#"if (window.speechSynthesis && !window.__speechUnlocked) {
            window.__speechUnlocked = true;
            document.addEventListener('pointerdown', () => {
                const u = new SpeechSynthesisUtterance(' ');
                u.volume = 0;
                speechSynthesis.speak(u);
            }, { once: true });
        }"#,
    );
}

/// Reads `text` aloud in Vietnamese, replacing anything still being read.
pub async fn speak(text: &str) -> Spoken {
    let mut eval = document::eval(
        r#"const text = await dioxus.recv();
        if (!window.speechSynthesis) { dioxus.send([false, false]); return; }
        const voices = speechSynthesis.getVoices();
        const vi = voices.find(v => v.lang.replace('_', '-').toLowerCase().startsWith('vi'));
        const u = new SpeechSynthesisUtterance(text);
        u.lang = 'vi-VN';
        if (vi) u.voice = vi;
        speechSynthesis.cancel();
        speechSynthesis.speak(u);
        await new Promise(r => setTimeout(r, 400));
        dioxus.send([voices.length === 0 || !!vi, speechSynthesis.speaking || speechSynthesis.pending]);"#,
    );
    let _ = eval.send(text.to_string());
    match eval.recv::<(bool, bool)>().await {
        Ok((vietnamese_voice, started)) => Spoken { vietnamese_voice, started },
        Err(_) => Spoken { vietnamese_voice: true, started: false },
    }
}
