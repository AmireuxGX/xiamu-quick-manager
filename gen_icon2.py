import os, shutil
from PIL import Image

SRC = r"C:\Users\Administrator\.dsh\attachments\v1\objects\05\05ce295f7ccfdee6b50cf3bf7699627689eaac586092d2cff89f9f0c756cb8b7"
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "src-tauri", "icons")
os.makedirs(OUT, exist_ok=True)

img = Image.open(SRC).convert("RGBA")
# 这张图是 1254x1254 的展示稿，圆角方块大约在 (118,116)-(1136,1134)
box = (118, 116, 1136, 1134)
icon = img.crop(box).resize((1024, 1024), Image.LANCZOS)

sizes = {
    "32x32.png": 32,
    "128x128.png": 128,
    "128x128@2x.png": 256,
    "icon.png": 512,
    "Square150x150Logo.png": 150,
    "Square44x44Logo.png": 44,
    "StoreLogo.png": 50,
}
for name, s in sizes.items():
    icon.resize((s, s), Image.LANCZOS).save(os.path.join(OUT, name))

icon.resize((256, 256), Image.LANCZOS).save(
    os.path.join(OUT, "icon.ico"),
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
icon.resize((512, 512), Image.LANCZOS).save(os.path.join(HERE, "app-icon.png"))
shutil.copyfile(SRC, os.path.join(HERE, "app-icon-source.png"))
print("icons updated from", box)
