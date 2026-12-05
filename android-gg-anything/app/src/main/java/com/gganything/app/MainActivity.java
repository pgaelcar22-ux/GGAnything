package com.gganything.app;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.File;

/**
 * MainActivity do GG Anything COMO APK (o criador).
 *
 * Abre a mesma interface app/ (index.html + criador.js + style.css +
 * lang.json, copiada para assets/creator/ por tools/sync-creator-assets.sh)
 * num WebView do sistema, em tela cheia.
 *
 * O JavaScript chama window.GGBridge.* (ver GGBridge.java), que chama o
 * mesmo núcleo Rust do app de Windows via JNI (libgg_anything.so).
 * Sem API Key, sem emoji, sem Linux.
 *
 * Login na IA: a página oficial da IA abre no mesmo WebView
 * (GGBridge.abrirLoginIa). O botão voltar do Android volta para o criador.
 * Arquivo do ícone: o seletor de arquivo do WebView (onShowFileChooser).
 */
public class MainActivity extends Activity {
    private WebView webView;
    private ValueCallback<Uri[]> seletorArquivoCallback;
    private static final int CODIGO_SELETOR_ARQUIVO = 1001;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        webView = new WebView(this);
        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setDatabaseEnabled(true);
        settings.setAllowFileAccess(true);
        settings.setAllowContentAccess(true);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        settings.setLoadWithOverviewMode(true);
        settings.setUseWideViewPort(true);
        settings.setSupportZoom(false);

        GGBridge bridge = new GGBridge(this, webView);
        webView.addJavascriptInterface(bridge, "GGBridge");
        webView.setWebViewClient(new WebViewClient());
        webView.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> filePathCallback,
                                             FileChooserParams fileChooserParams) {
                if (seletorArquivoCallback != null) {
                    seletorArquivoCallback.onReceiveValue(null);
                }
                seletorArquivoCallback = filePathCallback;
                Intent intent = fileChooserParams.createIntent();
                try {
                    startActivityForResult(intent, CODIGO_SELETOR_ARQUIVO);
                } catch (Exception e) {
                    seletorArquivoCallback = null;
                    return false;
                }
                return true;
            }
        });

        // Pastas do Rust: filesDir (config/sessão) + saída dos jogos.
        File saida = new File(getExternalFilesDir(null), "GGAnything");
        if (!saida.exists()) {
            saida.mkdirs();
        }
        GGBridge.initNativo(getFilesDir().getAbsolutePath(), saida.getAbsolutePath());

        webView.loadUrl("file:///android_asset/creator/index.html");
        setContentView(webView);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == CODIGO_SELETOR_ARQUIVO && seletorArquivoCallback != null) {
            Uri[] resultado = WebChromeClient.FileChooserParams.parseResult(resultCode, data);
            seletorArquivoCallback.onReceiveValue(resultado);
            seletorArquivoCallback = null;
        }
    }

    @Override
    public void onBackPressed() {
        if (webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }

    @Override
    protected void onDestroy() {
        if (webView != null) {
            webView.destroy();
        }
        super.onDestroy();
    }
}
