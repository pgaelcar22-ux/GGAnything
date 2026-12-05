/* GG Anything — criador.js
 * Interface do app. Sem emoji, só ícones SVG.
 * Comunicação com o Rust: window.ipc.postMessage(JSON) — wry (Windows).
 * No Android (GG Anything como APK), a ponte é window.GGBridge.*
 * (android-gg-anything/, Java -> JNI -> mesmo núcleo Rust, src/jni.rs).
 * Se abrir no navegador comum (sem window.ipc nem window.GGBridge),
 * funciona em modo demonstração: valida, mostra o progresso e explica
 * que o CRIAR JOGO completo roda dentro do app Rust.
 * Traduções: tenta carregar lang.json; se falhar, usa LANG_EMBUTIDO.
 */

const LANG_EMBUTIDO = {
  pt: { subtitle: "Crie seu jogo em C++ + WebGPU, sem programar", trocar_idioma: "Trocar Idioma", label_ia: "Inteligência Artificial", ia_local: "IA Local (Ollama / LM Studio / GPT4All)", login_ia: "Entrar com a IA", sair_ia: "Sair da IA", label_nome: "Nome do App / Nome do Jogo", placeholder_nome: "Ex: San Andreas Mini", label_icone: "Subir ícone do App", btn_escolher_icone: "Escolher ícone", icone_padrao: "Ícone padrão de controle", icone_seguro: "Ícone verificado e seguro", icone_malicioso: "Ícone malicioso detectado! Troque o ícone por outro seguro.", icone_pequeno: "Ícone pequeno, pode ficar embaçado.", label_prompt: "O que o jogo tem que ter?", placeholder_prompt: "Descreva o jogo: mundo aberto, carros, missões, gráficos 3D...", label_alvos: "Gerar para", alvo_windows: "Windows (.exe)", alvo_apk: "Android (APK)", package_id: "Package id do APK (ex: com.seuestudio.meujogo)", btn_criar: "CRIAR JOGO", btn_criando: "Criando...", status_gerando: "Gerando código...", status_seguranca: "Verificando segurança...", status_compilando: "Compilando...", status_empacotando: "Empacotando...", status_pronto: "Pronto! Salvo", footer: "GG Anything • Feito em Rust • Jogo em C++ + WebGPU / WebGL + WASM • Seguro", sair_app: "Sair do App", popup_sair_titulo: "Sair do GG Anything?", popup_sair_texto: "Tem certeza que quer sair? Seu login vai continuar salvo.", popup_sim: "Sim, sair", popup_nao: "Cancelar", logado_como: "Logado como:", usando_ia: "Usando:", erro_nome: "Digite o nome do jogo.", erro_prompt: "Descreva o jogo no prompt.", erro_prompt_curto: "Descreva o jogo com pelo menos 10 caracteres.", codigo_invalido: "Código inválido, gerando de novo com segurança...", configuracoes: "Configurações" },
  en: { subtitle: "Create your game in C++ + WebGPU, without coding", trocar_idioma: "Change Language", label_ia: "Artificial Intelligence", ia_local: "Local AI (Ollama / LM Studio / GPT4All)", login_ia: "Sign in with AI", sair_ia: "Sign out of AI", label_nome: "App Name / Game Name", placeholder_nome: "Ex: San Andreas Mini", label_icone: "Upload App Icon", btn_escolher_icone: "Choose icon", icone_padrao: "Default controller icon", icone_seguro: "Icon verified and safe", icone_malicioso: "Malicious icon detected! Replace the icon with a safe one.", icone_pequeno: "Icon is small, it may look blurry.", label_prompt: "What should the game have?", placeholder_prompt: "Describe the game: open world, cars, missions, 3D graphics...", label_alvos: "Generate for", alvo_windows: "Windows (.exe)", alvo_apk: "Android (APK)", package_id: "APK package id (ex: com.yourstudio.mygame)", btn_criar: "CREATE GAME", btn_criando: "Creating...", status_gerando: "Generating code...", status_seguranca: "Checking security...", status_compilando: "Compiling...", status_empacotando: "Packaging...", status_pronto: "Done! Saved", footer: "GG Anything • Made in Rust • Game in C++ + WebGPU / WebGL + WASM • Safe", sair_app: "Exit App", popup_sair_titulo: "Exit GG Anything?", popup_sair_texto: "Are you sure you want to exit? Your login will stay saved.", popup_sim: "Yes, exit", popup_nao: "Cancel", logado_como: "Signed in as:", usando_ia: "Using:", erro_nome: "Enter the game name.", erro_prompt: "Describe the game in the prompt.", erro_prompt_curto: "Describe the game with at least 10 characters.", codigo_invalido: "Invalid code, generating again safely...", configuracoes: "Settings" },
  es: { subtitle: "Crea tu juego en C++ + WebGPU, sin programar", trocar_idioma: "Cambiar Idioma", label_ia: "Inteligencia Artificial", ia_local: "IA Local (Ollama / LM Studio / GPT4All)", login_ia: "Iniciar sesión con la IA", sair_ia: "Cerrar sesión de la IA", label_nome: "Nombre de la App / Nombre del Juego", placeholder_nome: "Ej: San Andreas Mini", label_icone: "Subir ícono de la App", btn_escolher_icone: "Elegir ícono", icone_padrao: "Ícono de control predeterminado", icone_seguro: "Ícono verificado y seguro", icone_malicioso: "¡Ícono malicioso detectado! Cambia el ícono por otro seguro.", icone_pequeno: "Ícono pequeño, puede verse borroso.", label_prompt: "¿Qué debe tener el juego?", placeholder_prompt: "Describe el juego: mundo abierto, autos, misiones, gráficos 3D...", label_alvos: "Generar para", alvo_windows: "Windows (.exe)", alvo_apk: "Android (APK)", package_id: "Package id del APK (ej: com.tuestudio.mijuego)", btn_criar: "CREAR JUEGO", btn_criando: "Creando...", status_gerando: "Generando código...", status_seguranca: "Verificando seguridad...", status_compilando: "Compilando...", status_empacotando: "Empaquetando...", status_pronto: "¡Listo! Guardado", footer: "GG Anything • Hecho en Rust • Juego en C++ + WebGPU / WebGL + WASM • Seguro", sair_app: "Salir de la App", popup_sair_titulo: "¿Salir de GG Anything?", popup_sair_texto: "¿Estás seguro de que quieres salir? Tu inicio de sesión seguirá guardado.", popup_sim: "Sí, salir", popup_nao: "Cancelar", logado_como: "Sesión iniciada como:", usando_ia: "Usando:", erro_nome: "Escribe el nombre del juego.", erro_prompt: "Describe el juego en el prompt.", erro_prompt_curto: "Describe el juego con al menos 10 caracteres.", codigo_invalido: "Código inválido, generando de nuevo con seguridad...", configuracoes: "Configuración" }
};

let LANG = LANG_EMBUTIDO;
let idiomaAtual = "pt";

function enviarIpc(obj) {
  if (window.ipc && window.ipc.postMessage) {
    window.ipc.postMessage(JSON.stringify(obj));
    return true;
  }
  // Android (criador como APK): ponte GGBridge, mesmo núcleo Rust via JNI.
  if (window.GGBridge) {
    try {
      if (obj.tipo === "escolher_idioma" || obj.tipo === "trocar_idioma") {
        if (obj.idioma) window.GGBridge.salvarIdioma(obj.idioma);
        return true;
      }
      if (obj.tipo === "sair_ia") {
        if (obj.provedor) window.GGBridge.sairIa(obj.provedor);
        return true;
      }
      if (obj.tipo === "sair_app") {
        window.GGBridge.sairApp();
        return true;
      }
      if (obj.tipo === "login_ia") {
        const url = window.GGBridge.urlLoginOficial(obj.provedor || "qwen");
        if (url) window.GGBridge.abrirLoginIa(url);
        return true;
      }
    } catch (e) { /* sem ponte Rust: cai no modo demonstração abaixo */ }
  }
  return false;
}

function t(chave) {
  const d = LANG[idiomaAtual] || LANG.pt;
  return d[chave] || LANG.pt[chave] || chave;
}

function aplicarIdioma(cod) {
  window.__ggIdioma = cod;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const chave = el.getAttribute("data-i18n");
    if (LANG[cod] && LANG[cod][chave]) el.textContent = LANG[cod][chave];
  });
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => {
    const chave = el.getAttribute("data-i18n-ph");
    if (LANG[cod] && LANG[cod][chave]) el.setAttribute("placeholder", LANG[cod][chave]);
  });
  document.documentElement.lang = cod === "pt" ? "pt-BR" : cod === "es" ? "es" : "en";
}

function escolherIdioma(cod) {
  aplicarIdioma(cod);
  enviarIpc({ tipo: "escolher_idioma", idioma: cod });
  document.getElementById("tela-idioma").classList.add("hidden");
  document.getElementById("tela-app").classList.remove("hidden");
}

function mostrarTelaIdioma() {
  document.getElementById("tela-app").classList.add("hidden");
  document.getElementById("tela-idioma").classList.remove("hidden");
}

// ---------- Ícone ----------
let iconeBase64 = null;
let iconeNome = null;
let iconeOk = true;

function mostrarAvisoIcone(texto, tipo) {
  const el = document.getElementById("aviso-icone");
  el.textContent = texto;
  el.className = "aviso " + tipo;
  el.classList.remove("hidden");
}

function validarIconeJS(bytes, nome) {
  // Checagem rápida no frontend (a varredura completa é no Rust).
  const partes = nome.split(".");
  const ext = partes[partes.length - 1].toLowerCase();
  if (["exe", "bat", "cmd", "sh", "ps1", "scr", "com", "msi", "js", "vbs"].includes(ext)) {
    return t("icone_malicioso");
  }
  if (bytes.length > 5 * 1024 * 1024) return "Ícone muito grande: máximo 5 MB.";
  const png = bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4E && bytes[3] === 0x47;
  const jpg = bytes[0] === 0xFF && bytes[1] === 0xD8 && bytes[2] === 0xFF;
  const ico = bytes[0] === 0x00 && bytes[1] === 0x00 && bytes[2] === 0x01 && bytes[3] === 0x00;
  if (!png && !jpg && !ico) return t("icone_malicioso");
  return null;
}

document.getElementById("btn-escolher-icone").addEventListener("click", () => {
  document.getElementById("input-icone").click();
});

document.getElementById("input-icone").addEventListener("change", (e) => {
  const arquivo = e.target.files[0];
  if (!arquivo) return;
  const leitor = new FileReader();
  leitor.onload = () => {
    const bytes = new Uint8Array(leitor.result);
    const erro = validarIconeJS(bytes, arquivo.name);
    if (erro) {
      iconeOk = false;
      iconeBase64 = null;
      mostrarAvisoIcone(erro, "erro");
      document.getElementById("btn-criar").disabled = true;
      return;
    }
    iconeOk = true;
    document.getElementById("btn-criar").disabled = false;
    // base64 sem o prefixo data:
    let bin = "";
    const pedaco = 0x8000;
    for (let i = 0; i < bytes.length; i += pedaco) {
      bin += String.fromCharCode.apply(null, bytes.subarray(i, i + pedaco));
    }
    iconeBase64 = btoa(bin);
    iconeNome = arquivo.name;
    const previa = document.getElementById("previa-icone");
    previa.src = URL.createObjectURL(arquivo);
    previa.classList.remove("hidden");
    mostrarAvisoIcone(t("icone_seguro"), "ok");
  };
  leitor.readAsArrayBuffer(arquivo);
});

// ---------- Prompt / contador ----------
const promptEl = document.getElementById("prompt-jogo");
promptEl.addEventListener("input", () => {
  document.getElementById("contador").textContent = String(promptEl.value.length);
});

// ---------- IA ----------
document.getElementById("btn-login-ia").addEventListener("click", () => {
  const provedor = document.getElementById("select-ia").value;
  const status = document.getElementById("status-ia");
  status.classList.remove("hidden");
  status.textContent = t("usando_ia") + " " + provedor + " — login na página oficial dentro do app.";
  enviarIpc({ tipo: "login_ia", provedor });
});
document.getElementById("btn-sair-ia").addEventListener("click", () => {
  const provedor = document.getElementById("select-ia").value;
  enviarIpc({ tipo: "sair_ia", provedor });
  const status = document.getElementById("status-ia");
  status.classList.add("hidden");
});

// ---------- CRIAR JOGO ----------
function definirProgresso(pct, texto) {
  document.getElementById("barra-preenchimento").style.width = pct + "%";
  document.getElementById("status-texto").textContent = texto;
}

document.getElementById("btn-criar").addEventListener("click", () => {
  const nome = document.getElementById("nome-jogo").value.trim();
  const prompt = promptEl.value.trim();
  if (!nome) { alert(t("erro_nome")); return; }
  if (!prompt) { alert(t("erro_prompt")); return; }
  if (prompt.length < 10) { alert(t("erro_prompt_curto")); return; }
  if (!iconeOk) { alert(t("icone_malicioso")); return; }
  const alvos = [];
  if (document.getElementById("alvo-windows").checked) alvos.push("windows");
  if (document.getElementById("alvo-apk").checked) alvos.push("apk");
  const btn = document.getElementById("btn-criar");
  btn.disabled = true;
  btn.querySelector("span").textContent = t("btn_criando");
  document.getElementById("progresso").classList.remove("hidden");
  document.getElementById("resultado").classList.add("hidden");
  definirProgresso(20, t("status_gerando"));
  setTimeout(() => definirProgresso(40, t("status_seguranca")), 600);
  setTimeout(() => definirProgresso(65, t("status_compilando")), 1200);
  setTimeout(() => definirProgresso(85, t("status_empacotando")), 1800);
  if (window.GGBridge && window.GGBridge.criarJogo) {
    const pkg = document.getElementById("package-id").value.trim();
    setTimeout(() => {
      try {
        const res = window.GGBridge.criarJogo(nome, prompt, JSON.stringify(alvos), iconeBase64 || "", iconeNome || "", pkg);
        window.__ggResultado(res);
      } catch (e) {
        window.__ggResultado("ERRO: " + (e && e.message ? e.message : e));
      }
    }, 100);
    return;
  }
  const enviado = enviarIpc({
    tipo: "criar_jogo",
    nome_jogo: nome,
    prompt,
    alvos,
    icone_base64: iconeBase64,
    icone_nome: iconeNome,
    package_id: document.getElementById("package-id").value.trim() || null,
  });
  if (!enviado) {
    // Modo demonstração no navegador comum.
    setTimeout(() => {
      window.__ggResultado("Jogo validado no navegador (modo demonstração).\nNome: " + nome + "\nLinguagem travada: C++ + WebGPU / WebGL + WASM\nPara gerar o .exe e o APK de verdade, rode o app GG Anything em Rust (cargo run --release).");
    }, 2200);
  }
});

// Resposta do Rust (main.rs chama window.__ggResultado).
window.__ggResultado = function (texto) {
  definirProgresso(100, t("status_pronto"));
  const el = document.getElementById("resultado");
  el.textContent = texto;
  el.classList.remove("hidden");
  const btn = document.getElementById("btn-criar");
  btn.disabled = false;
  btn.querySelector("span").textContent = t("btn_criar");
};

// ---------- Sair do App ----------
document.getElementById("btn-sair").addEventListener("click", () => {
  document.getElementById("popup-sair").classList.remove("hidden");
});
document.getElementById("popup-nao").addEventListener("click", () => {
  document.getElementById("popup-sair").classList.add("hidden");
});
document.getElementById("popup-sim").addEventListener("click", () => {
  enviarIpc({ tipo: "sair_app" });
  // Sem window.ipc (navegador comum): só fecha o popup.
  document.getElementById("popup-sair").classList.add("hidden");
});
document.getElementById("btn-config").addEventListener("click", mostrarTelaIdioma);

// ---------- Idioma: 1 clique, sem botão Entrar ----------
document.querySelectorAll(".linha-idioma").forEach((btn) => {
  btn.addEventListener("click", () => escolherIdioma(btn.getAttribute("data-idioma")));
});

// ---------- Inicialização ----------
(async function init() {
  try {
    const resp = await fetch("lang.json");
    if (resp.ok) {
      const json = await resp.json();
      if (json.pt && json.en && json.es) LANG = json;
    }
  } catch (e) { /* usa o embutido */ }
  let salvo = window.__GG_IDIOMA_SALVO;
  if (!salvo && window.GGBridge && window.GGBridge.idiomaSalvo) {
    try { salvo = window.GGBridge.idiomaSalvo() || null; } catch (e) { /* sem ponte */ }
  }
  if (salvo && LANG[salvo]) {
    aplicarIdioma(salvo);
    document.getElementById("tela-idioma").classList.add("hidden");
    document.getElementById("tela-app").classList.remove("hidden");
  } else {
    aplicarIdioma("pt");
  }
})();
