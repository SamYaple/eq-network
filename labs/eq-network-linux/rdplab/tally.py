import re, sys
rows = [list(map(int, re.findall(r"\d+", line))) for line in open(sys.argv[1]) if line.startswith("client ")]
if not rows:
    print("  the server saw nobody")
    sys.exit()
over = {}
for r in rows:
    key = {0: "open", 1: "closed by the client", 2: "lost", 3: "closed by the server"}[r[5]] + (f" (reason {r[6]})" if r[5] == 2 else "")
    over[key] = over.get(key, 0) + 1
s = lambda i: sum(r[i] for r in rows)
print(f"  server: {len(rows)} connections, {over}; {s(2)} messages out of order, {s(4)} not taken; dropped for a packet number seen before {s(7)}, for one too old {s(8)}; "
      f"messages that came twice {s(9)}, its own repeats {s(10)}")
