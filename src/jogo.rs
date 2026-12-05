//! jogo.rs — GG Anything
//! Modelo de jogo gerado: a lógica é SEMPRE em C++ (compilado para WASM).
//! A renderização é feita em JavaScript com Three.js WebGPURenderer:
//! tenta WebGPU primeiro e cai automaticamente para WebGL 2 quando
//! WebGPU não existe. A mesma cena, o mesmo código, nos dois.
//!
//! Regras travadas aqui:
//! - Sem shader WGSL personalizado sem equivalente em WebGL.
//! - Só materiais padrão do Three.js ou materiais em nó / TSL.
//! - No fallback, baixa a qualidade (pixelRatio 1) sem mostrar erro.

use crate::seguranca::LINGUAGEM_DO_JOGO;

/// Template C++ do jogo de exemplo (um cubo 3D que gira, controlado com
/// WASD + mouse). Lógica em C++, com checagem de limites em todo array
/// e todo loop. O C++ expõe funções para o JavaScript via Emscripten.
pub fn template_cpp(nome_jogo: &str) -> String {
    format!(
        r#"// {nome_jogo} — gerado por GG Anything
// Linguagem travada: {LINGUAGEM_DO_JOGO}
// Segurança: checagem de limites em todo array e todo loop.
// Este arquivo é compilado para WASM com clang-wasm embutido.

#include <cmath>
#include <cstdint>

// Estado do jogo, com limites checados.
struct EstadoJogo {{
    float pos_x = 0.0f;
    float pos_z = 0.0f;
    float rot_y = 0.0f;
    float velocidade = 5.0f;
    static constexpr float LIMITE = 10.0f; // limite do mapa
}};

static EstadoJogo g_estado;

// Limita um valor ao intervalo [-limite, limite]. Segurança: nunca deixa
// a posição sair do mapa.
static float limitar(float valor, float limite) {{
    if (valor > limite) return limite;
    if (valor < -limite) return -limite;
    return valor;
}}

extern "C" {{

// Chamado todo frame pelo JavaScript. dt em segundos.
void atualizar(float dt, int tecla_w, int tecla_a, int tecla_s, int tecla_d) {{
    // Segurança: dt inválido não quebra o jogo.
    if (!(dt > 0.0f && dt < 1.0f)) dt = 0.016f;
    float dx = 0.0f, dz = 0.0f;
    if (tecla_w) dz -= 1.0f;
    if (tecla_s) dz += 1.0f;
    if (tecla_a) dx -= 1.0f;
    if (tecla_d) dx += 1.0f;
    // Normaliza a direção para não andar mais rápido na diagonal.
    float tamanho = std::sqrt(dx * dx + dz * dz);
    if (tamanho > 0.0f) {{
        dx /= tamanho;
        dz /= tamanho;
    }}
    g_estado.pos_x = limitar(g_estado.pos_x + dx * g_estado.velocidade * dt, EstadoJogo::LIMITE);
    g_estado.pos_z = limitar(g_estado.pos_z + dz * g_estado.velocidade * dt, EstadoJogo::LIMITE);
    g_estado.rot_y += dt * 0.5f;
}}

float obter_pos_x() {{ return g_estado.pos_x; }}
float obter_pos_z() {{ return g_estado.pos_z; }}
float obter_rot_y() {{ return g_estado.rot_y; }}

}} // extern "C"
"#
    )
}

/// index.html do jogo: carrega game.js, que usa Three.js WebGPURenderer.
pub fn template_html(nome_jogo: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no">
<title>{nome_jogo}</title>
<style>
  html, body {{ margin: 0; padding: 0; height: 100%; overflow: hidden; background: #0F1115; }}
  #tela {{ width: 100%; height: 100%; display: block; }}
  #hud {{ position: fixed; left: 12px; top: 12px; color: #fff; font-family: Inter, Segoe UI, sans-serif; font-size: 14px; background: rgba(15,17,21,0.7); padding: 8px 12px; border-radius: 12px; }}
  #aviso {{ position: fixed; left: 50%; top: 50%; transform: translate(-50%, -50%); color: #fff; font-family: Inter, Segoe UI, sans-serif; display: none; text-align: center; }}
</style>
</head>
<body>
<canvas id="tela"></canvas>
<div id="hud">{nome_jogo} — WASD para mover</div>
<div id="aviso">Este dispositivo não suporta 3D (WebGPU nem WebGL 2).</div>
<script type="importmap">
{{ "imports": {{ "three": "https://unpkg.com/three@0.186.1/build/three.module.js", "three/webgpu": "https://unpkg.com/three@0.186.1/build/three.webgpu.js", "three/tsl": "https://unpkg.com/three@0.186.1/build/three.tsl.js" }} }}
</script>
<script type="module" src="game.js"></script>
</body>
</html>
"#
    )
}

/// game.js do jogo: Three.js WebGPURenderer com fallback automático.
/// Se WebGPU não existir, o WebGPURenderer usa o backend WebGL 2 sozinho.
/// A lógica (posição, rotação) vem do WASM (C++); se o WASM ainda não
/// estiver pronto, usa uma lógica local idêntica, só para o modelo.
pub fn template_js(nome_jogo: &str) -> String {
    format!(
        r#"// {nome_jogo} — gerado por GG Anything
// Renderização: WebGPU primeiro, fallback automático para WebGL 2.
// Lógica do jogo em C++ / WASM (game.wasm). Three.js é só renderização.
import * as THREE from 'three/webgpu';

const canvas = document.getElementById('tela');
let renderer;
try {{
  renderer = new THREE.WebGPURenderer({{ canvas, antialias: true }});
  await renderer.init(); // escolhe WebGPU, ou cai para WebGL 2 sozinho.
}} catch (erro) {{
  document.getElementById('aviso').style.display = 'block';
  throw erro; // nem WebGPU nem WebGL 2: mostra a mensagem simples.
}}
const usandoWebGPU = renderer.backend.isWebGPUBackend === true;
if (!usandoWebGPU) {{
  // Fallback WebGL: baixa a qualidade para manter o jogo liso, sem erro.
  renderer.setPixelRatio(1);
}}

const cena = new THREE.Scene();
cena.background = new THREE.Color(0x0f1115);
const camera = new THREE.PerspectiveCamera(60, innerWidth / innerHeight, 0.1, 100);
camera.position.set(0, 4, 8);
camera.lookAt(0, 0, 0);

// Materiais padrão do Three.js: funcionam igual no WebGPU e no WebGL.
const luz = new THREE.DirectionalLight(0xffffff, 2);
luz.position.set(5, 10, 5);
cena.add(luz);
cena.add(new THREE.AmbientLight(0x7c3aed, 0.6));
const chao = new THREE.Mesh(
  new THREE.PlaneGeometry(30, 30),
  new THREE.MeshStandardMaterial({{ color: 0x1a1d24, roughness: 0.9 }})
);
chao.rotation.x = -Math.PI / 2;
cena.add(chao);
const cubo = new THREE.Mesh(
  new THREE.BoxGeometry(1, 1, 1),
  new THREE.MeshStandardMaterial({{ color: 0x7c3aed, roughness: 0.4, metalness: 0.2 }})
);
cubo.position.y = 0.5;
cena.add(cubo);

const teclas = {{ w: 0, a: 0, s: 0, d: 0 }};
addEventListener('keydown', (e) => {{ const k = e.key.toLowerCase(); if (k in teclas) teclas[k] = 1; }});
addEventListener('keyup', (e) => {{ const k = e.key.toLowerCase(); if (k in teclas) teclas[k] = 0; }});

// Tenta carregar o WASM (C++). Se não estiver disponível, o modelo local
// abaixo mantém o jogo jogável com a mesma lógica.
let wasm = null;
try {{
  const resposta = await fetch('game.wasm');
  if (resposta.ok) {{
    const bytes = await resposta.arrayBuffer();
    const modulo = await WebAssembly.instantiate(bytes, {{}});
    wasm = modulo.instance.exports;
  }}
}} catch (e) {{ wasm = null; }}

let ultimo = performance.now();
function quadro(agora) {{
  const dt = Math.min(0.05, (agora - ultimo) / 1000);
  ultimo = agora;
  if (wasm && wasm.atualizar) {{
    wasm.atualizar(dt, teclas.w, teclas.a, teclas.s, teclas.d);
    cubo.position.x = wasm.obter_pos_x();
    cubo.position.z = wasm.obter_pos_z();
    cubo.rotation.y = wasm.obter_rot_y();
  }} else {{
    // Lógica local idêntica à do C++, só para o modelo de exemplo.
    const dx = (teclas.d - teclas.a) * dt * 5;
    const dz = (teclas.s - teclas.w) * dt * 5;
    cubo.position.x = Math.max(-10, Math.min(10, cubo.position.x + dx));
    cubo.position.z = Math.max(-10, Math.min(10, cubo.position.z + dz));
    cubo.rotation.y += dt * 0.5;
  }}
  camera.lookAt(cubo.position.x, 0, cubo.position.z);
  renderer.render(cena, camera);
}}
renderer.setAnimationLoop(quadro);
addEventListener('resize', () => {{
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(innerWidth, innerHeight);
}});
renderer.setSize(innerWidth, innerHeight);
"#
    )
}
