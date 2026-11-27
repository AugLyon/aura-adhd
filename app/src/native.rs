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

/// Opens the microphone and streams its loudness: one number from 0 to 1 about every 100 ms,
/// or -1 when the microphone can't be used (denied, missing). The JS stops once [`stop_mic`] runs.
pub fn start_mic() -> document::Eval {
    document::eval(
        r#"window.__micStop = false;
        let stream, ctx, timer;
        const cleanup = () => {
            clearInterval(timer);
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
            timer = setInterval(() => {
                if (window.__micStop) { cleanup(); return; }
                analyser.getFloatTimeDomainData(buf);
                let sum = 0;
                for (const v of buf) sum += v * v;
                dioxus.send(Math.min(1, Math.sqrt(sum / buf.length) * 6));
            }, 100);
            await new Promise(() => {});
        } catch (e) {
            console.error('AURA mic: ' + e + ' secure=' + window.isSecureContext + ' origin=' + location.origin);
            cleanup();
            dioxus.send(-1);
        }"#,
    )
}

/// Turns the microphone off (also when the screen is left before it finished starting).
pub fn stop_mic() {
    document::eval("window.__micStop = true");
}
