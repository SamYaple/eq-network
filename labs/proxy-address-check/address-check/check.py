"""The login server is at an address that goes away and comes back while the proxy runs, as when
Wi-Fi drops for a moment. The server itself listens on every address all the time."""
import os, socket, struct, subprocess, sys, threading, time

CARD = "Loopback Pseudo-Interface 1"
SERVER = "10.77.9.9"
peers = []


def netsh(*words):
    done = subprocess.run(["netsh", "interface", "ipv4", *words], capture_output=True, text=True)
    if done.returncode:
        print("      netsh:", done.returncode, (done.stdout + done.stderr).strip()[:300])


def there():
    probe = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        probe.bind((SERVER, 0))
        return True
    except OSError:
        return False
    finally:
        probe.close()


def address(present):
    if present:
        netsh("add", "address", CARD, SERVER, "255.255.0.0", "store=active")
    else:
        netsh("delete", "address", CARD, SERVER, "store=active")
    for _ in range(80):
        if there() == present:
            break
        time.sleep(0.25)
    time.sleep(1)
    print(f"   {SERVER} is {'there' if there() else 'gone'}")


def login_server():
    listener = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    listener.bind(("0.0.0.0", 5998))
    while True:
        try:
            data, peer = listener.recvfrom(2048)
        except OSError:
            continue
        if data[:2] == b"\0\1":
            peers.append(peer[0])
            answer = b"\0\2" + data[6:10] + b"\0" * 4 + bytes([2, 0, 0]) + struct.pack("!I", 512)
            listener.sendto(answer, peer)


threading.Thread(target=login_server, daemon=True).start()

for name in sys.argv[1:]:
    label, binary = name.split("=", 1)
    print(f"== the proxy {label}")
    address(True)
    proxy = subprocess.Popen([binary, "--nocapture", "--test-threads=1"], stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT, text=True, env={**os.environ, "LAB_SERVER": SERVER})
    port = 0
    for line in proxy.stdout:
        if "PORT " in line:
            port = int(line.split("PORT ")[1])
            break
    said = []
    threading.Thread(target=lambda: said.extend(proxy.stdout), daemon=True).start()

    def log_in(code):
        eq = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        eq.settimeout(1)
        del said[:], peers[:]
        got = "NO ANSWER for EQ"
        for _ in range(3):
            eq.sendto(b"\0\1" + struct.pack("!III", 2, code, 512), ("127.0.0.1", port))
            try:
                got = f"EQ gets its session (opcode {eq.recv(2048)[1]})"
                break
            except OSError:
                pass
        print(f"   log in: {got}; the server saw {peers}; the proxy says {[line.strip() for line in said][:1]}")

    log_in(1)
    address(False)
    log_in(2)
    address(True)
    log_in(3)
    log_in(4)
    proxy.kill()
