# La police d'emoji EN COULEUR du bureau sous Linux (M-6, vague 4M) — fabriquée une fois, commitée.
#
# Pourquoi : GPUI dessine le texte sous Linux par cosmic-text + swash, qui ne savent rendre que les
# emoji en bitmap (CBDT) ou en COLR v0. Fedora 43 (donc Bazzite) livre Noto Color Emoji en COLR v1
# (`Noto-COLRv1.ttf`) : swash n'en tire AUCUN pixel, les emoji sont invisibles. L'app embarque donc
# la Noto Color Emoji en CBDT, sous un nom de FAMILLE à elle (« Tentacle Color Emoji ») pour que le
# repli du texte la trouve sans hésiter avec celle du système ; le nom PostScript reste
# « NotoColorEmoji » : c'est lui qui fait dessiner la police en couleur par GPUI
# (`gpui_wgpu::cosmic_text_system::check_is_known_emoji_font`).
#
# Source : googlefonts/noto-emoji @ 99701e07d3d1fe1bdbcdb14964547f0fd592966f, `2D/fonts/NotoColorEmoji.ttf`
# (sha256 15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44), SIL OFL 1.1 sans nom réservé.
#   python3 -I apps/desktop/tools/emoji_font.py <NotoColorEmoji.ttf> \
#     apps/desktop/crates/tentacle-gpui-kit/assets/fonts/emoji/TentacleColorEmoji.ttf
# Seule la table `name` change (familles 1, 4, 16 ; nouvelle table posée en fin de fichier), sommes
# de contrôle recalculées. Python seul, sans fonttools.
import hashlib
import struct
import sys

SOURCE_SHA256 = "15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44"
FAMILY = "Tentacle Color Emoji"
RENAMED = {1: FAMILY, 4: FAMILY, 16: FAMILY}


def checksum(data: bytes) -> int:
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF


def encode(platform: int, text: str) -> bytes:
    return text.encode("utf-16-be") if platform in (0, 3) else text.encode("mac_roman")


def rebuilt_name(table: bytes) -> bytes:
    fmt, count, storage = struct.unpack(">HHH", table[:6])
    assert fmt == 0, "table name au format 0 attendue"
    records, strings = [], b""
    for i in range(count):
        p, e, l, n, length, off = struct.unpack(">6H", table[6 + 12 * i : 18 + 12 * i])
        raw = table[storage + off : storage + off + length]
        if n in RENAMED:
            raw = encode(p, RENAMED[n])
        records.append(struct.pack(">6H", p, e, l, n, len(raw), len(strings)))
        strings += raw
    header = struct.pack(">HHH", 0, count, 6 + 12 * count)
    return header + b"".join(records) + strings


def main(src: str, dst: str) -> None:
    font = bytearray(open(src, "rb").read())
    digest = hashlib.sha256(font).hexdigest()
    if digest != SOURCE_SHA256:
        sys.exit(f"source inattendue : {digest}")
    num = struct.unpack(">H", font[4:6])[0]
    dir_of = {bytes(font[12 + 16 * i : 16 + 16 * i]): 12 + 16 * i for i in range(num)}
    at = dir_of[b"name"]
    off, length = struct.unpack(">II", font[at + 8 : at + 16])
    name = rebuilt_name(bytes(font[off : off + length]))
    font += b"\0" * (-len(font) % 4)
    new_off = len(font)
    font += name + b"\0" * (-len(name) % 4)
    font[at + 4 : at + 16] = struct.pack(">III", checksum(name), new_off, len(name))
    head = struct.unpack(">I", font[dir_of[b"head"] + 8 : dir_of[b"head"] + 12])[0]
    font[head + 8 : head + 12] = b"\0\0\0\0"
    font[head + 8 : head + 12] = struct.pack(">I", (0xB1B0AFBA - checksum(bytes(font))) & 0xFFFFFFFF)
    open(dst, "wb").write(font)
    print(f"{dst} : {len(font)} octets, famille « {FAMILY} »")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
