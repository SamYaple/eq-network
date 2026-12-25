"""Starts the proxy with a made-up EverQuest folder, ends it in one way and
looks at eqhost.txt. Contacts no login server and no SSO backend."""
import os, pathlib, signal, socket, subprocess, sys, tempfile, time

ORIGINAL = "[LoginServer]\nHost=login.example.test:5998\n"


def windows_session_end(pid):
    """What Windows sends to every top-level window when the user signs out."""
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.SendMessageTimeoutW.argtypes = [
        wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM,
        wintypes.UINT, wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
    windows = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def found(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid:
            windows.append(hwnd)
        return True

    user32.EnumWindows(found, 0)
    answers = []
    for message, wparam in (0x0011, 0), (0x0016, 1):  # WM_QUERYENDSESSION, WM_ENDSESSION
        for hwnd in windows:
            answer = ctypes.c_size_t()
            sent = user32.SendMessageTimeoutW(
                hwnd, message, wparam, 0x80000000, 2, 5000, ctypes.byref(answer))
            answers.append((bool(sent), answer.value))
    return f"{len(windows)} windows answered {answers}"


def mac_quit(pid):
    """The same request as Cmd+Q, the Dock's Quit and the logout send."""
    script = ('ObjC.import("AppKit"); const app = '
              f"$.NSRunningApplication.runningApplicationWithProcessIdentifier({pid});"
              ' app.isNil() ? "not found" : "asked: " + app.terminate')
    done = subprocess.run(["osascript", "-l", "JavaScript", "-e", script],
                          capture_output=True, text=True)
    return (done.stdout + done.stderr).strip()


def run(exe, how, background):
    folder = pathlib.Path(tempfile.mkdtemp(prefix="exit-check-")).resolve()
    eq = folder / "EverQuest"
    eq.mkdir()
    (eq / "eqgame.exe").write_bytes(b"MZ")
    host = eq / "eqhost.txt"
    host.write_text(ORIGINAL)
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    (folder / "proxyconfig.ini").write_text(
        f"[DEFAULT]\neq_directory = {eq}\nproxy_enabled = True\nproxy_only = True\n"
        f"listen_port = {port}\nlogin_server = 127.0.0.1\nlogin_port = 9\n"
        "launch_startup = False\n")
    output = folder / "output.txt"
    with output.open("w") as log:
        app = subprocess.Popen(
            [str(exe)] + ["--background"] * background, cwd=folder,
            stdin=subprocess.PIPE, stdout=log, stderr=log,
            env=dict(os.environ, P99_LOGIN_PROXY_CONTROL="stdin-v1"))
    name = f"{how}{'' if background else ', window open'}"
    deadline = time.monotonic() + 60
    while host.read_text() == ORIGINAL and time.monotonic() < deadline and app.poll() is None:
        time.sleep(0.2)
    if host.read_text() == ORIGINAL:
        print(f"   {name}: the proxy did not start, exit code {app.poll()}")
        print(output.read_text(errors="replace")[-3000:])
        app.kill()
        return
    time.sleep(3)
    said, start = "", time.monotonic()
    if how == "Windows session end":
        said = windows_session_end(app.pid)
    elif how == "macOS quit":
        said = mac_quit(app.pid)
    elif how == "launcher asks to quit":
        app.stdin.write(b"quit\n")
    else:
        app.send_signal(getattr(signal, how))
    if how != "macOS quit":
        app.stdin.close()
    took = time.monotonic() - start
    try:
        # Windows ends a process as soon as its windows have answered.
        code = app.wait(0.5 if how == "Windows session end" else 10)
    except subprocess.TimeoutExpired:
        app.kill()
        app.wait()
        code = "killed"
    after = host.read_text()
    result = "RESTORED" if after.split() == ORIGINAL.split() else f"LEFT ON THE PROXY: {after.split()}"
    print(f"   {name}: {result} (exit code {code}, {took:.1f} s) {said}")
    lines = output.read_text(errors="replace").splitlines()
    for at, line in enumerate(lines):
        if "panicked" in line:
            print("      " + " | ".join(lines[at:at + 3]))


ways = {
    "win32": [("Windows session end", True), ("Windows session end", False), ("launcher asks to quit", True)],
    "darwin": [("macOS quit", True), ("macOS quit", False), ("SIGTERM", True), ("SIGINT", True), ("launcher asks to quit", True)],
    "linux": [("SIGTERM", True), ("SIGTERM", False), ("SIGINT", True), ("launcher asks to quit", True)],
}[sys.platform]
for how, background in ways:
    run(pathlib.Path(sys.argv[1]).resolve(), how, background)
sys.stdout.flush()
