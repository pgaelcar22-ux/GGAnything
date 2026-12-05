# src/game_template/ — jogo de exemplo

Modelo de jogo gerado pelo GG Anything.

- main.cpp — lógica do jogo em C++ (WASD, limites checados).
- index.html — carrega game.js com import map do Three.js.
- game.js — Three.js WebGPURenderer: tenta WebGPU, cai para WebGL 2 sozinho.

Para jogar: sirva esta pasta com um servidor local (ex: python3 -m http.server) e abra index.html.
O WASM (game.wasm) é gerado ao compilar main.cpp com clang.wasm (ver compiler/README.md).
Sem o WASM, o game.js usa uma lógica local idêntica, só para o modelo.
