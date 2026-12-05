// Teste de Jogo — gerado por GG Anything
// Renderização: WebGPU primeiro, fallback automático para WebGL 2.
// Lógica do jogo em C++ / WASM (game.wasm). Three.js é só renderização.
import * as THREE from 'three/webgpu';

const canvas = document.getElementById('tela');
let renderer;
try {
  renderer = new THREE.WebGPURenderer({ canvas, antialias: true });
  await renderer.init(); // escolhe WebGPU, ou cai para WebGL 2 sozinho.
} catch (erro) {
  document.getElementById('aviso').style.display = 'block';
  throw erro; // nem WebGPU nem WebGL 2: mostra a mensagem simples.
}
const usandoWebGPU = renderer.backend.isWebGPUBackend === true;
if (!usandoWebGPU) {
  // Fallback WebGL: baixa a qualidade para manter o jogo liso, sem erro.
  renderer.setPixelRatio(1);
}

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
  new THREE.MeshStandardMaterial({ color: 0x1a1d24, roughness: 0.9 })
);
chao.rotation.x = -Math.PI / 2;
cena.add(chao);
const cubo = new THREE.Mesh(
  new THREE.BoxGeometry(1, 1, 1),
  new THREE.MeshStandardMaterial({ color: 0x7c3aed, roughness: 0.4, metalness: 0.2 })
);
cubo.position.y = 0.5;
cena.add(cubo);

const teclas = { w: 0, a: 0, s: 0, d: 0 };
addEventListener('keydown', (e) => { const k = e.key.toLowerCase(); if (k in teclas) teclas[k] = 1; });
addEventListener('keyup', (e) => { const k = e.key.toLowerCase(); if (k in teclas) teclas[k] = 0; });

// Tenta carregar o WASM (C++). Se não estiver disponível, o modelo local
// abaixo mantém o jogo jogável com a mesma lógica.
let wasm = null;
try {
  const resposta = await fetch('game.wasm');
  if (resposta.ok) {
    const bytes = await resposta.arrayBuffer();
    const modulo = await WebAssembly.instantiate(bytes, {});
    wasm = modulo.instance.exports;
  }
} catch (e) { wasm = null; }

let ultimo = performance.now();
function quadro(agora) {
  const dt = Math.min(0.05, (agora - ultimo) / 1000);
  ultimo = agora;
  if (wasm && wasm.atualizar) {
    wasm.atualizar(dt, teclas.w, teclas.a, teclas.s, teclas.d);
    cubo.position.x = wasm.obter_pos_x();
    cubo.position.z = wasm.obter_pos_z();
    cubo.rotation.y = wasm.obter_rot_y();
  } else {
    // Lógica local idêntica à do C++, só para o modelo de exemplo.
    const dx = (teclas.d - teclas.a) * dt * 5;
    const dz = (teclas.s - teclas.w) * dt * 5;
    cubo.position.x = Math.max(-10, Math.min(10, cubo.position.x + dx));
    cubo.position.z = Math.max(-10, Math.min(10, cubo.position.z + dz));
    cubo.rotation.y += dt * 0.5;
  }
  camera.lookAt(cubo.position.x, 0, cubo.position.z);
  renderer.render(cena, camera);
}
renderer.setAnimationLoop(quadro);
addEventListener('resize', () => {
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(innerWidth, innerHeight);
});
renderer.setSize(innerWidth, innerHeight);
