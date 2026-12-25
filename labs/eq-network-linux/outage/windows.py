"""Can a connected UDP socket on Windows live on after its adapter was off? Compares one that is
left alone with ones that are connected again after a refused send."""
import socket, subprocess, sys, threading, time

name, own = sys.argv[1:3]
stranger = own.rsplit(".", 1)[0] + ".77"


def shell(command):
    done = subprocess.run(["powershell", "-NoProfile", "-Command", command], capture_output=True, text=True)
    return (done.stdout + done.stderr).strip()


def told(error):
    return f"{error.winerror or error}"


class Player:
    def __init__(self, peer, again):
        self.s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.s.bind(("0.0.0.0", 0))
        self.s.connect(peer)
        self.s.settimeout(0.05)
        self.peer, self.again, self.heard, self.failed = peer, again, 0, set()
        self.port = self.s.getsockname()[1]
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while True:
            try:
                self.s.recv(100)
                self.heard += 1
            except TimeoutError:
                pass
            except OSError as error:
                self.failed.add(told(error))
                time.sleep(0.05)

    def send(self):
        try:
            self.s.send(b"x")
            return "sent"
        except OSError as error:
            if not self.again:
                return told(error)
            first = told(error)
        try:
            peer = self.s.getpeername()
        except OSError as error:
            peer = self.peer
            first += f", no peer ({told(error)})"
        try:
            self.s.connect(peer)
        except OSError as error:
            return f"{first}, connect {told(error)}"
        try:
            self.s.send(b"x")
            return f"{first}, connected again, sent"
        except OSError as error:
            return f"{first}, connected again, {told(error)}"


server = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
server.bind(("0.0.0.0", 6001))


def answer():
    while True:
        try:
            data, client = server.recvfrom(100)
            server.sendto(data, client)
        except OSError:
            time.sleep(0.01)


threading.Thread(target=answer, daemon=True).start()


def rounds(title, off, on):
    players = [Player((stranger, 5998), False), Player((stranger, 5998), True), Player((own, 6001), False), Player((own, 6001), True)]
    print(f"--- {title}\n{'':20} {'left alone':14} {'connected again':46} {'left alone, server here':26} connected again, server here", flush=True)

    def show(when):
        words = [p.send() for p in players]
        time.sleep(0.15)
        ports = "" if all(p.s.getsockname()[1] == p.port for p in players) else " PORT CHANGED"
        print(f"{when:20} {words[0]:14} {words[1]:46} {words[2] + f' ({players[2].heard} heard)':26} {words[3]} ({players[3].heard} heard){ports}", flush=True)

    show("connected")
    print(shell(off))
    for _ in range(4):
        show("off")
        time.sleep(0.4)
    print(shell(on))
    for second in range(12):
        state = shell(f"(Get-NetIPAddress -InterfaceAlias '{name}' -AddressFamily IPv4 -ErrorAction SilentlyContinue).AddressState") if second in (0, 3, 8) else ""
        show(f"on, {second} {state}")
        time.sleep(0.8)
    print("errors while reading:", [sorted(p.failed) for p in players], flush=True)


rounds("adapter off and on", f"Disable-NetAdapter -Name '{name}' -Confirm:$false", f"Enable-NetAdapter -Name '{name}' -Confirm:$false")
time.sleep(4)
rounds("address taken away and given back", f"Remove-NetIPAddress -InterfaceAlias '{name}' -IPAddress {own} -Confirm:$false",
       f"New-NetIPAddress -InterfaceAlias '{name}' -IPAddress {own} -PrefixLength 24 | Out-Null")
