package com.gganything.app;

import android.app.Activity;
import android.webkit.JavascriptInterface;
import android.webkit.WebView;
import java.lang.ref.WeakReference;

/**
 * GGBridge — ponte JavaScript <-> Rust no GG Anything como APK.
 *
 * O JavaScript (app/criador.js) chama window.GGBridge.*. Cada método
 * @JavascriptInterface abaixo delega para um método nativo estático
 * (native*), que é implementado em Rust em src/jni.rs e carregado de
 * libgg_anything.so. Os nomes nativos e os nomes JNI têm que bater
 * exatamente: Java_com_gganything_app_GGBridge_nativeCriarJogo, etc.
 *
 * Se a .so não estiver presente (build sem cargo-ndk), os métodos nativos
 * lançam UnsatisfiedLinkError — o JavaScript trata isso como "sem ponte
 * Rust" e mostra o modo demonstração, sem quebrar a interface.
 */
public class GGBridge {
    private final WeakReference<Activity> activityRef;
    private final WeakReference<WebView> webViewRef;

    static {
        try {
            System.loadLibrary("gg_anything");
        } catch (UnsatisfiedLinkError e) {
            // Sem .so: a interface ainda abre, em modo demonstração.
            // O erro é explicado no JavaScript, não escondido.
            android.util.Log.w("GGAnything", "libgg_anything.so não encontrada: " + e.getMessage());
        }
    }

    public GGBridge(Activity activity, WebView webView) {
        this.activityRef = new WeakReference<>(activity);
        this.webViewRef = new WeakReference<>(webView);
    }

    // ---- Métodos nativos (Rust, src/jni.rs) ----
    public static native void nativeInit(String filesDir, String pastaSaida);
    public static native String nativeVersao();
    public static native String nativePlataforma();
    public static native String nativeIdiomaSalvo();
    public static native void nativeSalvarIdioma(String codigo);
    public static native String nativeDetectarIaLocal();
    public static native String nativeUrlLoginOficial(String provedor);
    public static native void nativeSairIa(String provedor);
    public static native String nativeVerificarIcone(String base64, String nome);
    public static native String nativeCriarJogo(String nome, String prompt, String alvosJson,
                                                String iconeBase64, String iconeNome,
                                                String packageId);

    /** Chamado uma vez pela MainActivity, antes de carregar a interface. */
    public static void initNativo(String filesDir, String pastaSaida) {
        try {
            nativeInit(filesDir, pastaSaida);
        } catch (UnsatisfiedLinkError e) {
            android.util.Log.w("GGAnything", "JNI init sem .so: " + e.getMessage());
        }
    }

    // ---- Métodos chamados pelo JavaScript (window.GGBridge.*) ----
    @JavascriptInterface
    public String versao() {
        try { return nativeVersao(); } catch (UnsatisfiedLinkError e) { return "1.0.0"; }
    }

    @JavascriptInterface
    public String plataforma() {
        return "android";
    }

    @JavascriptInterface
    public String idiomaSalvo() {
        try { return nativeIdiomaSalvo(); } catch (UnsatisfiedLinkError e) { return ""; }
    }

    @JavascriptInterface
    public void salvarIdioma(String codigo) {
        try { nativeSalvarIdioma(codigo); } catch (UnsatisfiedLinkError e) { /* sem .so */ }
    }

    @JavascriptInterface
    public String detectarIaLocal() {
        try { return nativeDetectarIaLocal(); } catch (UnsatisfiedLinkError e) { return ""; }
    }

    @JavascriptInterface
    public String urlLoginOficial(String provedor) {
        try { return nativeUrlLoginOficial(provedor); } catch (UnsatisfiedLinkError e) { return ""; }
    }

    @JavascriptInterface
    public void sairIa(String provedor) {
        try { nativeSairIa(provedor); } catch (UnsatisfiedLinkError e) { /* sem .so */ }
    }

    @JavascriptInterface
    public String verificarIcone(String base64, String nome) {
        try { return nativeVerificarIcone(base64, nome); }
        catch (UnsatisfiedLinkError e) { return "OK"; }
    }

    @JavascriptInterface
    public String criarJogo(String nome, String prompt, String alvosJson,
                            String iconeBase64, String iconeNome, String packageId) {
        try {
            return nativeCriarJogo(nome, prompt, alvosJson, iconeBase64, iconeNome, packageId);
        } catch (UnsatisfiedLinkError e) {
            return "ERRO: núcleo Rust (libgg_anything.so) não encontrado neste APK. "
                + "Recompile o APK com cargo-ndk (ver android-gg-anything/README.md).";
        }
    }

    /** Login na IA: abre a página oficial no mesmo WebView. Voltar volta ao criador. */
    @JavascriptInterface
    public void abrirLoginIa(String url) {
        Activity activity = activityRef.get();
        WebView webView = webViewRef.get();
        if (activity == null || webView == null || url == null || url.isEmpty()) return;
        activity.runOnUiThread(() -> webView.loadUrl(url));
    }

    /** Sair do App: fecha a Activity. NÃO apaga o login da IA. */
    @JavascriptInterface
    public void sairApp() {
        Activity activity = activityRef.get();
        if (activity != null) {
            activity.runOnUiThread(activity::finish);
        }
    }
}
