"""Draw Purple's icon: dark purple rounded square, violet rim, wolf ears, letter P."""
from PIL import Image, ImageDraw, ImageFont

S = 512
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
d.rounded_rectangle([16, 16, S - 16, S - 16], radius=110, fill=(38, 16, 74, 255),
                    outline=(167, 139, 250, 255), width=14)
# Wolf ears
d.polygon([(120, 170), (165, 60), (225, 150)], fill=(139, 92, 246, 255))
d.polygon([(392, 170), (347, 60), (287, 150)], fill=(139, 92, 246, 255))
try:
    font = ImageFont.truetype("arialbd.ttf", 300)
except OSError:
    font = ImageFont.load_default(size=300)
d.text((S / 2, S / 2 + 55), "P", font=font, anchor="mm", fill=(243, 239, 255, 255))
img.save("crates/shell/res/purple.ico",
         sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print("crates/shell/res/purple.ico")
