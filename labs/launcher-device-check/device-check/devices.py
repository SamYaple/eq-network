"""devices.py <old program> <new program>: puts two disk images in, saves a choice for a
folder on the first, takes them out, puts them in again in the same and in the other
order, and shows whether the choice is still known."""
import os, pathlib, subprocess, sys, tempfile
programs = {"old": sys.argv[1], "new": sys.argv[2]}
base = pathlib.Path(tempfile.mkdtemp()).resolve()
def run(*a):
    done = subprocess.run([str(x) for x in a], capture_output=True, text=True)
    return done.returncode, (done.stdout + done.stderr).strip()
MAC = sys.platform == "darwin"
LINUX = {
    "ext4": (["mkfs.ext4", "-q", "-F"], ["-o", "loop"]),
    "btrfs": (["mkfs.btrfs", "-q", "-f"], ["-o", "loop"]),
    "xfs": (["mkfs.xfs", "-q", "-f"], ["-o", "loop"]),
    "exFAT": (["mkfs.exfat"], ["-t", "exfat", "-o", "loop"]),
    "FAT32": (["mkfs.vfat", "-F", "32"], ["-t", "vfat", "-o", "loop"]),
    "NTFS with ntfs3": (["mkntfs", "-q", "-F", "-f"], ["-t", "ntfs3", "-o", "loop,force"]),
    "NTFS with ntfs-3g": (["mkntfs", "-q", "-F", "-f"], ["-t", "ntfs-3g", "-o", "loop"]),
}
def numbers(folder):
    s = os.stat(folder)
    return f"device {s.st_dev:#x}, file {s.st_ino}" + (f", created {s.st_birthtime}" if MAC else "")
for kind in ["APFS", "HFS+", "ExFAT", "MS-DOS FAT32"] if MAC else LINUX:
    name = kind.replace(" ", "-").replace("+", "")
    images = [base / f"{name}-{n}.{'dmg' if MAC else 'img'}" for n in "ab"]
    points = [base / f"{name}-{n}" for n in "ab"]
    trouble = []
    def step(*a):
        code, text = run(*a)
        if code: trouble.append(f"{' '.join(map(str, a))}: {text[-300:]}")
    for n, (image, point) in enumerate(zip(images, points)):
        point.mkdir()
        if MAC:
            step("hdiutil", "create", "-size", "100m", "-fs", kind, "-volname", f"EQ{n}", image)
        else:
            with open(image, "wb") as f: f.truncate(400 << 20)
            step(*LINUX[kind][0], image)
    def put_in(order):
        for n in order:
            if MAC: step("hdiutil", "attach", images[n], "-mountpoint", points[n], "-nobrowse")
            else: step("mount", *LINUX[kind][1], images[n], points[n])
    def take_out():
        for p in points: step(*(["hdiutil", "detach"] if MAC else ["umount"]), p)
    print(f"== {kind}")
    put_in([0, 1])
    if trouble: print("   ", *trouble, sep="\n    "); take_out(); continue
    for n in range(5): (points[0] / f"other{n}").mkdir()
    game = points[0] / "EverQuest"; game.mkdir()
    print(f"   first:             {numbers(game)}")
    for which, program in programs.items():
        print(f"      {which}: {run(program, 'save', base / 'settings' / (name + which + '.json'), game)[1]}")
    for label, order in (("same order again", [0, 1]), ("other order", [1, 0])):
        take_out(); put_in(order)
        print(f"   {label + ':':<18} {numbers(game)}")
        for which, program in programs.items():
            print(f"      {which}: {run(program, 'load', base / 'settings' / (name + which + '.json'), game)[1]}")
    take_out()
    if trouble: print("   trouble:", *trouble, sep="\n    ")
