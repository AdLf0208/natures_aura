#!/usr/bin/env python3
"""The parsed pixel assertion beside the aura bottle tint e2e screenshot.

Reads the PNG `ctl screenshot` writes (8-bit RGB/RGBA, non-interlaced; stdlib
only: zlib + struct) and classifies the two typed aura bottles on the open
inventory's hotbar row (overworld at hotbar.0 on the left, end at hotbar.8 on
the right):

  green   the overworld bottle's `layer1` overlay (the near-white
          `aura_bottle_overlay.png` the `layer1` slot is drawn with)
          multiplied by the overworld type's colour 0x89cc37: green clearly
          above red and blue, at the multiplier's channel ratios
  cork    the bottle body's `layer0` red cork (0xd46d49): still red above
          green above blue — the base layer stays untinted white
  end     the end-typed bottle on the right carries no green overlay pixel
          (its type colour 0x302624 is a dark neutral)

Usage: check_bottle_tint.py IMAGE green|no-green
  green     exit 0 only when the left (overworld) bottle carries the green
            overlay ratio AND its body cork, and the right (end) bottle has
            no green pixel (the differential)
  no-green  the SELFTEST inversion: exit 0 only when no green pixel is present
"""
import struct
import sys
import zlib

# `NaturesAuraAPI.AURA_TYPES`: TYPE_OVERWORLD 0x89cc37, TYPE_END 0x302624.
OVERWORLD_TINT = (0x89, 0xCC, 0x37)
END_TINT = (0x30, 0x26, 0x24)
# `aura_bottle.png` layer0's cork (0xd46d49), the untinted body marker.
CORK = (0xD4, 0x6D, 0x49)


def read_png(path):
    """(width, height, channels, pixels) of an 8-bit RGB/RGBA non-interlaced PNG."""
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"{path}: not a PNG")
    pos, idat, width, height, kind = 8, b"", 0, 0, 0
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        chunk_type = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        if chunk_type == b"IHDR":
            width, height, depth, kind, _, _, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
            if depth != 8 or kind not in (2, 6) or interlace:
                raise SystemExit(
                    f"{path}: unsupported PNG ({depth}-bit, type {kind}, interlace {interlace})"
                )
        elif chunk_type == b"IDAT":
            idat += chunk
        elif chunk_type == b"IEND":
            break
        pos += 12 + length
    raw = zlib.decompress(idat)
    channels = 4 if kind == 6 else 3
    stride = width * channels
    out = bytearray()
    previous = bytearray(stride)
    i = 0
    for _ in range(height):
        filter_type = raw[i]
        i += 1
        line = bytearray(raw[i:i + stride])
        i += stride
        if filter_type == 1:
            for x in range(channels, stride):
                line[x] = (line[x] + line[x - channels]) & 255
        elif filter_type == 2:
            for x in range(stride):
                line[x] = (line[x] + previous[x]) & 255
        elif filter_type == 3:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                line[x] = (line[x] + ((left + previous[x]) >> 1)) & 255
        elif filter_type == 4:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                up = previous[x]
                up_left = previous[x - channels] if x >= channels else 0
                p = left + up - up_left
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - up_left)
                pred = left if pa <= pb and pa <= pc else (up if pb <= pc else up_left)
                line[x] = (line[x] + pred) & 255
        elif filter_type != 0:
            raise SystemExit(f"{path}: unknown filter {filter_type}")
        out += line
        previous = line
    return width, height, channels, out


def is_green(r, g, b):
    """A near-white overlay pixel multiplied by the overworld 0x89cc37 tint."""
    return (
        g >= 90
        and r >= 45
        and 0.45 <= r / g <= 0.85
        and b <= 0.45 * g
        and g - b >= 55
    )


def is_cork(r, g, b):
    """The bottle body's untinted red cork (0xd46d49): red well above green."""
    return (
        r >= 130
        and 55 <= g <= 160
        and 25 <= b <= 120
        and r >= 1.45 * g
        and g >= b
        and g - b >= 12
    )


def main():
    modes = ("green", "no-green")
    if len(sys.argv) != 3 or sys.argv[2] not in modes:
        raise SystemExit("usage: check_bottle_tint.py IMAGE " + "|".join(modes))
    mode = sys.argv[2]
    width, height, channels, px = read_png(sys.argv[1])
    # The hotbar row inside the open inventory panel: below the player model
    # and above the bottom edge, on both GUI scales the hosted frame can use.
    y0, y1 = height * 55 // 100, height * 96 // 100
    mid = width // 2
    green_left = green_right = cork_left = cork_right = 0
    strongest = (0, 0, 0)
    for y in range(y0, y1):
        row = y * width * channels
        for x in range(0, width):
            p = row + x * channels
            r, g, b = px[p], px[p + 1], px[p + 2]
            if channels == 4 and px[p + 3] < 128:
                continue
            if is_green(r, g, b):
                if x < mid:
                    green_left += 1
                    if g - b > strongest[1] - strongest[2]:
                        strongest = (r, g, b)
                else:
                    green_right += 1
            elif is_cork(r, g, b):
                if x < mid:
                    cork_left += 1
                else:
                    cork_right += 1
    print(
        f"bottle tint frame {width}x{height}: green_left={green_left} green_right={green_right}"
        f" cork_left={cork_left} cork_right={cork_right} strongest={strongest}"
    )
    if mode == "no-green":
        if green_left or green_right:
            print(
                f"FAIL: the aura bottle's green overlay is there "
                f"({green_left} left, {green_right} right) - the inversion is not empty"
            )
            return 1
        print("no green bottle overlay pixels")
        return 0
    if green_left < 20:
        print(
            f"FAIL: only {green_left} green overlay pixels on the overworld bottle - "
            f"the overlay is not tinted 0x89cc37"
        )
        return 1
    if green_right:
        print(
            f"FAIL: the end-typed bottle shows {green_right} green overlay pixels - "
            f"its type colour 0x302624 must be dark neutral"
        )
        return 1
    if cork_left < 12:
        print(
            f"FAIL: only {cork_left} red cork pixels on the overworld bottle - "
            f"the base layer is not untinted white"
        )
        return 1
    r, g, b = strongest
    if g == 0 or not 0.45 <= r / g <= 0.85 or not 0.15 <= b / g <= 0.45:
        print(
            f"FAIL: the strongest green overlay pixel {strongest} does not carry "
            f"the 0x89cc37 multiplier {OVERWORLD_TINT}"
        )
        return 1
    print(
        f"the aura bottle's overlay renders the overworld green ({green_left} pixels, "
        f"strongest {strongest} ~ 0x89cc37) over its untinted body ({cork_left} cork "
        f"pixels), while the end-typed bottle has no green overlay ({green_right}); "
        f"end colour {END_TINT} and cork {CORK}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
