"""What `connect` says about an address that no route leads to."""
import socket

for family, peer in ((socket.AF_INET6, "2001:db8::1"), (socket.AF_INET6, "2606:4700::1"), (socket.AF_INET, "127.0.0.1")):
    s = socket.socket(family, socket.SOCK_DGRAM)
    s.bind(("::" if family == socket.AF_INET6 else "0.0.0.0", 0))
    try:
        s.connect((peer, 5998))
        print(peer, "connected from", s.getsockname()[0])
    except OSError as error:
        print(peer, "connect:", error)
