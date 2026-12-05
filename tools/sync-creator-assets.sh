#!/bin/sh
# tools/sync-creator-assets.sh — GG Anything como APK
# Copia a MESMA interface app/ para o wrapper Android, sem duplicar código.
# NÃO edite os arquivos copiados em android-gg-anything/.../assets/creator/:
# edite app/ e rode este script de novo. O workflow do GitHub roda ele
# antes de compilar o APK.
# Uso: sh tools/sync-creator-assets.sh   (a partir da raiz do projeto)
set -e
cd "$(dirname "$0")/.."
DEST="android-gg-anything/app/src/main/assets/creator"
mkdir -p "$DEST"
cp app/index.html app/criador.js app/style.css app/lang.json "$DEST/"
echo "Interface do criador sincronizada em $DEST/"
ls -l "$DEST"
