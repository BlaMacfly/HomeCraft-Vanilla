# Relais TCP local qui journalise les 64 premiers octets de chaque paquet (diagnostic de l'authentification d'un vrai client).
# Usage : python -I Tests/AuthProxy.py 13999 3726 <journal> ; pointer realmlist.wtf du client de TEST sur 127.0.0.1:13999.
# Ayant servi le 2026-12-13 à établir que le Wow.exe 2.4.3 repackagé annonce le build 8610 (docs/preuves/auth-8610-capture.txt).
import socket, threading, sys, time
LP, RP, OUT = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
lock = threading.Lock()
def log(s):
    with lock:
        with open(OUT, 'a', encoding='utf-8') as f: f.write(time.strftime('%H:%M:%S ') + s + '\n')
def pipe(a, b, tag):
    try:
        while True:
            d = a.recv(4096)
            if not d: log(tag + ' fermeture'); break
            log(f'{tag} {len(d)} o : {d[:64].hex()}')
            b.sendall(d)
    except Exception as e: log(f'{tag} erreur {e}')
    finally:
        for s in (a, b):
            try: s.shutdown(socket.SHUT_RDWR)
            except Exception: pass
srv = socket.socket(); srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); srv.bind(('127.0.0.1', LP)); srv.listen(5)
log(f'proxy {LP} -> {RP}')
while True:
    c, addr = srv.accept(); log(f'connexion {addr}')
    r = socket.create_connection(('127.0.0.1', RP))
    threading.Thread(target=pipe, args=(c, r, 'client->realmd'), daemon=True).start()
    threading.Thread(target=pipe, args=(r, c, 'realmd->client'), daemon=True).start()
