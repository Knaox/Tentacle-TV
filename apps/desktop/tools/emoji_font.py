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
# Deux tables changent, chacune réécrite en fin de fichier, sommes de contrôle recalculées :
# - `name` : familles 1, 4, 16 ;
# - `cmap` : « m » (U+006D) pointe sur le glyphe de l'espace (vide). GPUI écarte au chargement toute
#   police sans glyphe pour « m » (`gpui_wgpu::cosmic_text_system::load_family` : l'éditeur mesure
#   la cadratine sur lui) — le repli d'emoji restait VIDE et cosmic-text retombait sur la police du
#   système (COLR v1 : rien de dessiné ; relevé du 06/12, `theme/emoji_render_tests.rs`). Le « m » de
#   l'app vient toujours de Figtree ou Bricolage : ce glyphe-là n'est jamais dessiné.
# Python seul, sans fonttools.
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


def with_m_probe(table: bytes) -> bytes:
    """La table `cmap` où U+006D pointe sur le glyphe de U+0020 (sous-table 3/10 au format 12)."""
    version, count = struct.unpack(">HH", table[:4])
    records = [struct.unpack(">HHI", table[4 + 8 * i : 12 + 8 * i]) for i in range(count)]
    subtables = []
    for platform, encoding, offset in records:
        fmt = struct.unpack(">H", table[offset : offset + 2])[0]
        if fmt == 12:
            length, _, n_groups = struct.unpack(">III", table[offset + 4 : offset + 16])
            groups = [
                struct.unpack(">III", table[offset + 16 + 12 * g : offset + 28 + 12 * g]) for g in range(n_groups)
            ]
            space = next(gid + 0x20 - start for start, end, gid in groups if start <= 0x20 <= end)
            assert space != 0 and not any(start <= 0x6D <= end for start, end, _ in groups), "cmap inattendue"
            groups = sorted(groups + [(0x6D, 0x6D, space)])
            body = struct.pack(">HHIII", 12, 0, 16 + 12 * len(groups), 0, len(groups))
            body += b"".join(struct.pack(">III", *group) for group in groups)
        elif fmt == 14:
            length = struct.unpack(">I", table[offset + 2 : offset + 6])[0]
            body = table[offset : offset + length]
        else:
            raise SystemExit(f"sous-table cmap au format {fmt} inattendue")
        subtables.append((platform, encoding, body))
    out_records, out_bodies, at = b"", b"", 4 + 8 * len(subtables)
    for platform, encoding, body in subtables:
        out_records += struct.pack(">HHI", platform, encoding, at)
        out_bodies += body
        at += len(body)
    return struct.pack(">HH", version, len(subtables)) + out_records + out_bodies


def replace_table(font: bytearray, dir_of: dict, tag: bytes, table: bytes) -> None:
    """Pose `table` en fin de fichier et y fait pointer l'entrée `tag` du répertoire."""
    at = dir_of[tag]
    font += b"\0" * (-len(font) % 4)
    new_off = len(font)
    font += table + b"\0" * (-len(table) % 4)
    font[at + 4 : at + 16] = struct.pack(">III", checksum(table), new_off, len(table))


def main(src: str, dst: str) -> None:
    font = bytearray(open(src, "rb").read())
    digest = hashlib.sha256(font).hexdigest()
    if digest != SOURCE_SHA256:
        sys.exit(f"source inattendue : {digest}")
    num = struct.unpack(">H", font[4:6])[0]
    dir_of = {bytes(font[12 + 16 * i : 16 + 16 * i]): 12 + 16 * i for i in range(num)}
    for tag, rebuild in ((b"name", rebuilt_name), (b"cmap", with_m_probe)):
        off, length = struct.unpack(">II", font[dir_of[tag] + 8 : dir_of[tag] + 16])
        replace_table(font, dir_of, tag, rebuild(bytes(font[off : off + length])))
    head = struct.unpack(">I", font[dir_of[b"head"] + 8 : dir_of[b"head"] + 12])[0]
    font[head + 8 : head + 12] = b"\0\0\0\0"
    font[head + 8 : head + 12] = struct.pack(">I", (0xB1B0AFBA - checksum(bytes(font))) & 0xFFFFFFFF)
    open(dst, "wb").write(font)
    print(f"{dst} : {len(font)} octets, famille « {FAMILY} », « m » muet")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
