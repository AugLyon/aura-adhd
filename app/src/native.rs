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

/// A short buzz, e.g. when a 5th AAC card is tapped. Android only: iOS WebViews have no vibration.
pub fn nudge() {
    document::eval("navigator.vibrate && navigator.vibrate(60)");
}

/// NFR-SENS-04: a second click on the same control within 300 ms is dropped, so a shaky double tap counts once.
/// The PIN pad is left out: a parent may type the same digit quickly.
pub fn debounce_taps() {
    document::eval(
        r#"if (!window.__tapDebounce) {
            window.__tapDebounce = true;
            let lastEl = null, lastAt = 0;
            window.addEventListener('click', e => {
                const el = e.target.closest('button, [role=button], a');
                if (!el || el.closest('.pin-pad')) return;
                const now = performance.now();
                if (el === lastEl && now - lastAt < 300) {
                    e.stopImmediatePropagation();
                    e.preventDefault();
                    return;
                }
                lastEl = el;
                lastAt = now;
            }, true);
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

/// Opens the microphone and streams its loudness in dBFS (-100 to 0) about every 100 ms,
/// or `null` when the microphone can't be used (denied, missing).
/// The JS stops once [`stop_mic`] runs, or by itself after 30 s (NFR-RES-01).
pub fn start_mic() -> document::Eval {
    document::eval(
        r#"window.__micStop = false;
        let stream, ctx, timer, cap;
        const cleanup = () => {
            clearInterval(timer);
            clearTimeout(cap);
            if (stream) stream.getTracks().forEach(t => t.stop());
            if (ctx) ctx.close();
        };
        try {
            stream = await navigator.mediaDevices.getUserMedia({ audio: true });
            if (window.__micStop) { cleanup(); return; }
            ctx = new (window.AudioContext || window.webkitAudioContext)();
            document.addEventListener('pointerdown', () => ctx.resume(), { once: true });
            await ctx.resume();
            const analyser = ctx.createAnalyser();
            analyser.fftSize = 1024;
            ctx.createMediaStreamSource(stream).connect(analyser);
            const buf = new Float32Array(analyser.fftSize);
            cap = setTimeout(() => { window.__micStop = true; }, 30000);
            timer = setInterval(() => {
                if (window.__micStop) { cleanup(); dioxus.send(-100); return; }
                analyser.getFloatTimeDomainData(buf);
                let sum = 0;
                for (const v of buf) sum += v * v;
                const rms = Math.sqrt(sum / buf.length);
                dioxus.send(Math.max(-100, 20 * Math.log10(rms)));
            }, 100);
            await new Promise(() => {});
        } catch (e) {
            console.error('AURA mic: ' + e + ' secure=' + window.isSecureContext + ' origin=' + location.origin);
            cleanup();
            dioxus.send(null);
        }"#,
    )
}

/// Turns the microphone off (also when the screen is left before it finished starting).
pub fn stop_mic() {
    document::eval("window.__micStop = true");
}
