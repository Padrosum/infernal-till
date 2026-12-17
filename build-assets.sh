#!/usr/bin/env bash
# Blender 5 başsız çalışır; elle .blend tutulmaz. Çıktı assets/models/ altındadır.
set -euo pipefail
cd "$(dirname "$0")"
blender -b --python-exit-code 1 -P blender/shop.py
blender -b --python-exit-code 1 -P blender/customers.py
# isteğe bağlı: ellerin kamera açısından önizlemesi renders/eller.png
if [ "${INFERNAL_PREVIEW:-0}" = 1 ]; then
  blender -b --python-exit-code 1 -P blender/preview_hands.py
fi
blender -b --python-exit-code 1 -P blender/ui.py
python3 tools/ui.py
python3 tools/sfx.py
echo "assets ready"
