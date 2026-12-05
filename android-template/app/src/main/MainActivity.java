package __PACKAGE_ID__;

import android.app.Activity;
import android.os.Bundle;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

/** MainActivity do jogo gerado pelo GG Anything.
 *  Abre o jogo (index.html + game.wasm) em WebView, em tela cheia.
 *  WebGPU: funciona no Android 12+ com Chrome 121+ e GPU compatível.
 *  Sem WebGPU, o jogo cai sozinho para WebGL 2 (Three.js WebGPURenderer).
 */
public class MainActivity extends Activity {
    private WebView webView;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        webView = new WebView(this);
        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setAllowFileAccess(true);
        settings.setAllowContentAccess(true);
        // WebGPU no WebView: habilitado no Chrome 121+ / WebView atualizado.
        webView.setWebViewClient(new WebViewClient());
        webView.loadUrl("file:///android_asset/index.html");
        setContentView(webView);
    }

    @Override
    public void onBackPressed() {
        if (webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }
}
