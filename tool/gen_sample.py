"""CadGo örnek çizimini üretir (yalnızca geliştirme aracı).

Kullanım:  python tool/gen_sample.py assets/samples/ornek_plan.dxf [R2000]
Gerekir:   pip install ezdxf
"""
import math
import sys

import ezdxf
from ezdxf.enums import TextEntityAlignment

out = sys.argv[1] if len(sys.argv) > 1 else "ornek_plan.dxf"
ver = sys.argv[2] if len(sys.argv) > 2 else "R2010"
doc = ezdxf.new(ver, setup=True)
doc.header["$INSUNITS"] = 4  # mm
if ver == "R2000":
    doc.header["$DWGCODEPAGE"] = "ANSI_1254"
msp = doc.modelspace()

for name, color, lt in [
    ("DUVAR", 7, "CONTINUOUS"),
    ("KAPI", 3, "CONTINUOUS"),
    ("PENCERE", 4, "CONTINUOUS"),
    ("OLCU", 2, "CONTINUOUS"),
    ("METIN", 7, "CONTINUOUS"),
    ("AKS", 1, "CENTER"),
    ("TARAMA", 8, "CONTINUOUS"),
    ("MOBILYA", 6, "CONTINUOUS"),
    ("GIZLI", 5, "HIDDEN"),
]:
    doc.layers.add(name, color=color, linetype=lt)

# Kapı bloğu
door = doc.blocks.new("KAPI_90")
door.add_line((0, 0), (0, 900))
door.add_arc((0, 0), 900, 0, 90)
door.add_line((0, 0), (900, 0), dxfattribs={"color": 0})

# Pencere bloğu
win = doc.blocks.new("PENCERE_120")
for y in (0, 80, 170, 250):
    win.add_line((0, y), (1200, y))
win.add_line((0, 0), (0, 250))
win.add_line((1200, 0), (1200, 250))

# Masa + sandalye bloğu (iç içe blok)
chair = doc.blocks.new("SANDALYE")
chair.add_lwpolyline([(0, 0), (450, 0), (450, 450), (0, 450)], close=True)
chair.add_lwpolyline([(0, 450), (450, 450), (450, 520), (0, 520)], close=True)
table = doc.blocks.new("MASA_TAKIMI")
table.add_circle((0, 0), 600)
for i in range(4):
    a = i * 90 + 45
    r = math.radians(a)
    rot = a + 90  # sırtı dışarı bakacak şekilde
    rr = math.radians(rot)
    cx, cy = 225, 260  # sandalye bloğunun yerel merkezi
    tx, ty = math.cos(r) * 820, math.sin(r) * 820
    ox = tx - (cx * math.cos(rr) - cy * math.sin(rr))
    oy = ty - (cx * math.sin(rr) + cy * math.cos(rr))
    table.add_blockref("SANDALYE", (ox, oy), dxfattribs={"rotation": rot})

# Başlık bloğu (öznitelikli)
tb = doc.blocks.new("ANTET")
tb.add_lwpolyline([(0, 0), (6000, 0), (6000, 1800), (0, 1800)], close=True)
tb.add_line((0, 900), (6000, 900))
tb.add_attdef("PROJE", (150, 1200), dxfattribs={"height": 350})
tb.add_attdef("CIZEN", (150, 300), dxfattribs={"height": 250})

W = 12000
H = 9000
t = 250
walls = {"layer": "DUVAR", "thickness": 2800}  # 3B görünüm için duvar yüksekliği
# Dış duvarlar (çift çizgi)
msp.add_lwpolyline([(0, 0), (W, 0), (W, H), (0, H)], close=True, dxfattribs=walls)
msp.add_lwpolyline([(t, t), (W - t, t), (W - t, H - t), (t, H - t)], close=True, dxfattribs=walls)
# İç duvarlar
for x0, y0, x1, y1 in [(7000, t, 7000 + 150, 5000), (t, 5000, 4000, 5150), (5000, 5000, W - t, 5150)]:
    msp.add_lwpolyline([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], close=True, dxfattribs=walls)

# Duvar taraması
hatch = msp.add_hatch(color=256, dxfattribs={"layer": "TARAMA"})
hatch.set_pattern_fill("ANSI31", scale=20)
hatch.paths.add_polyline_path([(0, 0), (W, 0), (W, H), (0, H)], is_closed=True, flags=1)
hatch.paths.add_polyline_path([(t, t), (W - t, t), (W - t, H - t), (t, H - t)], is_closed=True, flags=0)

# Banyo zemini (solid + kenar yolu ile yay)
bath = msp.add_hatch(color=151, dxfattribs={"layer": "TARAMA"})
ep = bath.paths.add_edge_path()
ep.add_line((7150, 5150), (W - t, 5150))
ep.add_line((W - t, 5150), (W - t, H - t))
ep.add_line((W - t, H - t), (8500, H - t))
ep.add_arc((8500, H - t - 1350), 1350, 90, 180)
ep.add_line((7150, H - t - 1350), (7150, 5150))

# Kapılar
msp.add_blockref("KAPI_90", (4000, 5150), dxfattribs={"layer": "KAPI"})
msp.add_blockref("KAPI_90", (7150, 3500), dxfattribs={"layer": "KAPI", "rotation": 90, "xscale": -1})
msp.add_blockref("KAPI_90", (1500, 0), dxfattribs={"layer": "KAPI", "rotation": 0})
# Pencereler (dizi)
msp.add_blockref("PENCERE_120", (1500, H - t), dxfattribs={"layer": "PENCERE"})
ins = msp.add_blockref("PENCERE_120", (8000, 0), dxfattribs={"layer": "PENCERE"})
ins.dxf.column_count = 2
ins.dxf.column_spacing = 2000

msp.add_blockref("MASA_TAKIMI", (3500, 2500), dxfattribs={"layer": "MOBILYA"})

# Mobilya: koltuk elipsi, spline halı
msp.add_ellipse((10000, 2500), major_axis=(1000, 0), ratio=0.5, dxfattribs={"layer": "MOBILYA"})
msp.add_spline([(8000, 1000), (9000, 1800), (10500, 1200), (11200, 2200), (11000, 4200)],
               dxfattribs={"layer": "MOBILYA", "color": 30})

# Akslar (kesikli çizgi tipi)
for x in (0, 7000, W):
    msp.add_line((x, -1500), (x, H + 1500), dxfattribs={"layer": "AKS"})
for y in (0, 5000, H):
    msp.add_line((-1500, y), (W + 1500, y), dxfattribs={"layer": "AKS"})
for i, x in enumerate((0, 7000, W)):
    msp.add_circle((x, H + 1900), 400, dxfattribs={"layer": "AKS"})
    msp.add_text(str(i + 1), height=400, dxfattribs={"layer": "AKS"}).set_placement(
        (x, H + 1900), align=TextEntityAlignment.MIDDLE_CENTER)

msp.add_lwpolyline([(500, 6000), (3000, 6000), (3000, 8200)], dxfattribs={"layer": "GIZLI"})

# Oda isimleri (Türkçe karakterler)
for name, x, y in [("SALON", 3500, 1200), ("MUTFAK", 9500, 3800), ("YATAK ODASI", 2000, 7000), ("BANYO", 9500, 7000)]:
    msp.add_text(name, height=300, dxfattribs={"layer": "METIN"}).set_placement(
        (x, y), align=TextEntityAlignment.MIDDLE_CENTER)
msp.add_text("Çalışma Köşesi — ğüşiöç İĞÜŞÖÇ", height=180, dxfattribs={"layer": "METIN", "rotation": 30}).set_placement((5200, 6200))
mt = msp.add_mtext("CadGo Örnek Proje\\PZemin Kat Planı\\P{\\C1;Ölçek 1/50}", dxfattribs={"layer": "METIN", "char_height": 250})
mt.set_location((W + 2500, H), attachment_point=1)
mt.dxf.width = 5000

# Ölçüler
dim_attr = {"layer": "OLCU"}
msp.add_linear_dim(base=(0, -800), p1=(0, 0), p2=(W, 0), dimstyle="EZDXF", dxfattribs=dim_attr,
                   override={"dimtxt": 250, "dimasz": 200, "dimexe": 100, "dimlfac": 1}).render()
msp.add_linear_dim(base=(-800, 0), p1=(0, 0), p2=(0, H), angle=90, dimstyle="EZDXF", dxfattribs=dim_attr,
                   override={"dimtxt": 250, "dimasz": 200, "dimlfac": 1}).render()
msp.add_linear_dim(base=(0, H + 700), p1=(0, H), p2=(7000, H), dimstyle="EZDXF", dxfattribs=dim_attr,
                   override={"dimtxt": 250, "dimasz": 200, "dimlfac": 1}).render()
msp.add_radius_dim(center=(3500, 2500), radius=600, angle=45, dimstyle="EZDXF", dxfattribs=dim_attr,
                   override={"dimtxt": 150, "dimasz": 120, "dimlfac": 1}).render()

# Antet
blk = msp.add_blockref("ANTET", (W + 2500, -1000))
blk.add_auto_attribs({"PROJE": "Konut Projesi", "CIZEN": "Çizen: CadGo"})

# Kalın polyline ve dolu SOLID (kuzey oku)
msp.add_lwpolyline([(W + 4000, 4000), (W + 6000, 4000)], dxfattribs={"const_width": 120, "color": 1})
msp.add_solid([(W + 5000, 5000), (W + 4600, 6200), (W + 5400, 6200)], dxfattribs={"color": 1})
msp.add_solid([(W + 5000, 7000), (W + 4600, 6200), (W + 5400, 6200)], dxfattribs={"color": 7})
msp.add_text("K", height=400).set_placement((W + 5000, 7500), align=TextEntityAlignment.BOTTOM_CENTER)
msp.add_point((W + 5000, 4600))

doc.saveas(out)
print("yazildi:", out, ver)
