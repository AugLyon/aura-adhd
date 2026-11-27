package dev.dioxus.main

import android.view.KeyEvent
import android.webkit.WebView

// The template adds this alias with the app id filled in; this file is copied verbatim, so it is written out here.
typealias BuildConfig = com.aura.app.BuildConfig

/**
 * The app keeps its own screen history (the Rust router), so the WebView never has a page to go back to
 * and the default Back key would close the app. Ask the page first: it goes back itself, or says "exit".
 */
class MainActivity : WryActivity() {
    private var page: WebView? = null

    override val handleBackNavigation: Boolean = false

    override fun onWebViewCreate(webView: WebView) {
        page = webView
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        val web = page
        if (keyCode == KeyEvent.KEYCODE_BACK && web != null) {
            if (event?.repeatCount == 0) {
                // JSON result: "exit" arrives with its quotes. No answer (page not ready) also closes the app.
                web.evaluateJavascript("window.__auraBack ? window.__auraBack() : 'exit'") { result ->
                    if (result != "\"handled\"") finish()
                }
            }
            return true
        }
        return super.onKeyDown(keyCode, event)
    }
}
