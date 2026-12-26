import struct
import sys


def function(path, name):
    image = open(path, "rb").read()
    (offset,), (size, count) = struct.unpack_from("<Q", image, 0x28), struct.unpack_from("<HH", image, 0x3A)
    sections = [struct.unpack_from("<IIQQQQIIQQ", image, offset + size * index) for index in range(count)]
    for _, kind, _, _, start, length, link, _, _, entry in sections:
        if kind != 2:
            continue
        names = sections[link][4]
        for at in range(start, start + length, entry):
            label, _, _, section, address, extent = struct.unpack_from("<IBBHQQ", image, at)
            if image[names + label:image.index(b"\0", names + label)].decode() == name:
                begin = address - sections[section][3] + sections[section][4]
                return image[begin:begin + extent]
    sys.exit(f"{name} is not in {path}")


program, target = sys.argv[1:]
open(target, "wb").write(function(program, "kernel::draw"))
