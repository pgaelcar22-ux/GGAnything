# compiler/ — Autocompilação embutida (GG Anything)

O GG Anything autocompila o C++ do jogo para WASM usando o compilador
embutido nesta pasta: `clang.wasm` + `wasm-ld.wasm` (~35 MB).
Sem instalar Emscripten, sem internet para compilar (depois do download).

## O que falta aqui (honesto)

Os binários `clang.wasm` e `wasm-ld.wasm` NÃO estão neste repositório:
são 35 MB de binários do Emscripten e não podem ser inventados.
Baixe uma vez, na primeira compilação:

1. Baixe o Emscripten 3.1.64 (ou mais novo):
   https://github.com/emscripten-core/emscripten/releases
2. Copie `clang.wasm` e `wasm-ld.wasm` para esta pasta (`compiler/`).
3. Rode o GG Anything de novo — a compilação passa a ser offline.

O código em `src/compiler.rs` verifica se os arquivos existem e
explica exatamente o que falta, em vez de fingir que compilou.

## Alternativa (desenvolvimento)

Se você já tem o Emscripten instalado no PC, pode compilar o jogo
manualmente com:
```
emcc main.cpp -O2 -s USE_WEBGPU=1 -o game.js
```
e colocar o `game.wasm` gerado na pasta do jogo. O GG Anything aceita
o WASM já compilado e empacota normalmente.
