//! Client World of Warcraft 3.3.5a (build 12340) minimal, sans interface, pour les tests d'intégration de HomeCraft
//! Edition WoTLK (jamais livré).
//!
//! Il parle le vrai protocole du jeu face à AzerothCore : authentification SRP6 auprès d'authserver, liste des royaumes,
//! session du monde avec chiffrement des en-têtes (ARC4-drop1024, clés HMAC-SHA1 de `AuthCrypt.cpp`), création et
//! connexion d'un personnage, discussion, mode absent et demande de déconnexion. Il prouve ce qu'aucun test sans client
//! ne peut prouver : plusieurs personnages d'un même compte connectés en même temps, refus de la session en trop,
//! refus de la déconnexion pour inactivité, réponses des bots. Chaque événement est écrit sur une ligne « EVENT … ».
//!
//! Exemple : hc-wowclient --account TEST --password-env HC_PW --char Testun --stay 60 --afk
//! Codes de sortie : 0 succès, 2 authentification, 3 session du monde, 4 personnage, 5 déconnecté par le serveur,
//! 6 pas de réponse chuchotée, 7 session refusée (compte déjà connecté : HomeCraft.MaxSessionsPerAccount).

use num_bigint::BigUint;
use sha1::{Digest, Sha1};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const N_HEX: &str = "894B645E89E1535BBDAD5B8B290650530801B18EBFBF5E8FAB3C82872A3E9BB7";
const BUILD: u16 = 12340;

const SMSG_AUTH_CHALLENGE: u16 = 0x1EC;
const CMSG_AUTH_SESSION: u32 = 0x1ED;
const SMSG_AUTH_RESPONSE: u16 = 0x1EE;
const CMSG_CHAR_ENUM: u32 = 0x037;
const SMSG_CHAR_ENUM: u16 = 0x03B;
const CMSG_CHAR_CREATE: u32 = 0x036;
const SMSG_CHAR_CREATE: u16 = 0x03A;
const CMSG_PLAYER_LOGIN: u32 = 0x03D;
const SMSG_CHARACTER_LOGIN_FAILED: u16 = 0x041;
const SMSG_LOGIN_VERIFY_WORLD: u16 = 0x236;
const CMSG_MESSAGECHAT: u32 = 0x095;
const SMSG_MESSAGECHAT: u16 = 0x096;
const CMSG_PING: u32 = 0x1DC;
const CMSG_LOGOUT_REQUEST: u32 = 0x04B;
const SMSG_LOGOUT_RESPONSE: u16 = 0x04C;
const SMSG_LOGOUT_COMPLETE: u16 = 0x04D;
const SMSG_TIME_SYNC_REQ: u16 = 0x390;
const SMSG_MOVE_SET_CAN_FLY: u16 = 0x343;
const SMSG_MOVE_UNSET_CAN_FLY: u16 = 0x344;
const CMSG_TIME_SYNC_RESP: u32 = 0x391;
const MSG_MOVE_TELEPORT_ACK: u16 = 0x0C7;
const SMSG_NEW_WORLD: u16 = 0x03E;
const SMSG_TRANSFER_PENDING: u16 = 0x03F;
const SMSG_TRANSFER_ABORTED: u16 = 0x040;
const MSG_MOVE_WORLDPORT_ACK: u32 = 0x0DC;
const CMSG_GAMEOBJ_USE: u32 = 0x0B1;
const CMSG_GOSSIP_SELECT_OPTION: u32 = 0x17C;
const SMSG_GOSSIP_MESSAGE: u16 = 0x17D;
/// HighGuid::GameObject d'AzerothCore : guid = (0xF110 << 48) | (entrée << 24) | numéro d'apparition
#[allow(dead_code)] // tests : construction d’un guid d’objet
const HIGHGUID_GAMEOBJECT: u64 = 0xF110;
const SMSG_UPDATE_OBJECT: u16 = 0x0A9;
const SMSG_COMPRESSED_UPDATE_OBJECT: u16 = 0x1F6;

const AUTH_OK: u8 = 0x0C;
const AUTH_ALREADY_ONLINE: u8 = 0x1D;
const CHAR_CREATE_SUCCESS: u8 = 0x2F;

const CHAT_MSG_SAY: u32 = 0x01;
const CHAT_MSG_WHISPER: u32 = 0x07;
const CHAT_MSG_AFK: u32 = 0x17;

/// Graines HMAC des clés ARC4 (AzerothCore, src/common/Cryptography/Authentication/AuthCrypt.cpp).
const SERVER_ENCRYPTION_KEY: [u8; 16] = [0xCC, 0x98, 0xAE, 0x04, 0xE8, 0x97, 0xEA, 0xCA, 0x12, 0xDD, 0xC0, 0x93, 0x42, 0x91, 0x53, 0x57];
const SERVER_DECRYPTION_KEY: [u8; 16] = [0xC2, 0xB3, 0x72, 0x3C, 0xC6, 0xAE, 0xD9, 0xB5, 0x34, 0x3C, 0x53, 0xEE, 0x2F, 0x43, 0x67, 0xCE];

fn event(msg: impl AsRef<str>) {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    println!("EVENT {t} {}", msg.as_ref());
    let _ = std::io::stdout().flush();
}

fn fail(code: i32, msg: impl AsRef<str>) -> ! {
    event(format!("ERROR {}", msg.as_ref()));
    std::process::exit(code);
}

fn sha1(parts: &[&[u8]]) -> [u8; 20] {
    let mut h = Sha1::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..20].copy_from_slice(&sha1(&[key]));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    let inner = sha1(&[&ipad, msg]);
    sha1(&[&opad, &inner])
}

/// ARC4 (RC4), 1024 premiers octets du flux jetés comme le fait le client 3.3.5a.
struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    fn new(key: &[u8]) -> Rc4 {
        let mut s = [0u8; 256];
        for (i, v) in s.iter_mut().enumerate() {
            *v = i as u8;
        }
        let mut j = 0u8;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        let mut r = Rc4 { s, i: 0, j: 0 };
        let mut drop = [0u8; 1024];
        r.apply(&mut drop);
        r
    }
    fn apply(&mut self, data: &mut [u8]) {
        for b in data.iter_mut() {
            self.i = self.i.wrapping_add(1);
            self.j = self.j.wrapping_add(self.s[self.i as usize]);
            self.s.swap(self.i as usize, self.j as usize);
            let k = self.s[(self.s[self.i as usize].wrapping_add(self.s[self.j as usize])) as usize];
            *b ^= k;
        }
    }
}

/// Entier → octets petit-boutistes de longueur fixe (les nombres SRP de WoW sont petit-boutistes).
fn le_bytes(n: &BigUint, len: usize) -> Vec<u8> {
    let mut v = n.to_bytes_le();
    v.resize(len, 0);
    v
}

struct Args {
    realm: String,
    account: String,
    password: String,
    character: String,
    race: u8,
    class: u8,
    lang: u32,
    stay: u64,
    afk: bool,
    logout_while_afk: bool,
    /// Messages dits à l'entrée dans le monde (option répétable, envoyés dans l'ordre : commandes MJ comprises)
    says: Vec<String>,
    /// Objet utilisé ensuite (entrée, numéro d'apparition) et texte de l'option de dialogue à choisir
    gossip_go: Option<(u32, u32, String)>,
    /// Messages dits après le dialogue (option répétable)
    after_says: Vec<String>,
    whisper: Option<(String, String)>,
    expect_reply_from: Option<String>,
    /// Adresse du monde à utiliser à la place de celle annoncée par le royaume (tests du tunnel multijoueur sur une
    /// seule machine : les ports locaux de l'invité diffèrent de ceux de l'hôte)
    world_override: Option<String>,
    /// Coupure brutale (socket fermé sans déconnexion) au lieu d'une déconnexion propre à la fin
    drop: bool,
}

fn parse_args() -> Args {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let password = match (get("--password"), get("--password-env")) {
        (Some(p), _) => p,
        (None, Some(var)) => std::env::var(&var).unwrap_or_else(|_| fail(1, format!("variable {var} absente"))),
        _ => fail(1, "--password ou --password-env requis"),
    };
    let all = |k: &str| a.iter().enumerate().filter(|(_, x)| *x == k).filter_map(|(i, _)| a.get(i + 1).cloned()).collect::<Vec<_>>();
    let whisper = a.iter().position(|x| x == "--whisper").and_then(|i| Some((a.get(i + 1)?.clone(), a.get(i + 2)?.clone())));
    Args {
        realm: get("--realm").unwrap_or_else(|| "127.0.0.1:3725".into()),
        account: get("--account").unwrap_or_else(|| fail(1, "--account requis")).to_ascii_uppercase(),
        password: password.to_ascii_uppercase(),
        character: get("--char").unwrap_or_else(|| fail(1, "--char requis")),
        race: get("--race").and_then(|v| v.parse().ok()).unwrap_or(1),
        class: get("--class").and_then(|v| v.parse().ok()).unwrap_or(1),
        lang: get("--lang").and_then(|v| v.parse().ok()).unwrap_or(7),
        stay: get("--stay").and_then(|v| v.parse().ok()).unwrap_or(10),
        afk: a.iter().any(|x| x == "--afk"),
        logout_while_afk: a.iter().any(|x| x == "--logout-while-afk"),
        says: all("--say"),
        gossip_go: a.iter().position(|x| x == "--gossip-go").and_then(|i| {
            Some((a.get(i + 1)?.parse().ok()?, a.get(i + 2)?.parse().ok()?, a.get(i + 3)?.clone()))
        }),
        after_says: all("--after-say"),
        whisper,
        expect_reply_from: get("--expect-reply-from"),
        world_override: get("--world-override"),
        drop: a.iter().any(|x| x == "--drop"),
    }
}

// ------------------------------------------------------------------ authserver (SRP6)

struct RealmLogin {
    key: [u8; 40],
    world_addr: String,
    realm_id: u8,
}

fn read_exact(s: &mut TcpStream, n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    s.read_exact(&mut b).unwrap_or_else(|e| fail(2, format!("lecture authserver : {e}")));
    b
}

fn realm_login(args: &Args) -> RealmLogin {
    let mut s = TcpStream::connect(&args.realm).unwrap_or_else(|e| fail(2, format!("connexion à authserver {} : {e}", args.realm)));
    s.set_read_timeout(Some(Duration::from_secs(15))).ok();

    // AUTH_LOGON_CHALLENGE
    let name = args.account.as_bytes();
    let mut body = Vec::new();
    body.extend_from_slice(b"WoW\0");
    body.extend_from_slice(&[3, 3, 5]);
    body.extend_from_slice(&BUILD.to_le_bytes());
    body.extend_from_slice(b"68x\0");
    body.extend_from_slice(b"niW\0");
    body.extend_from_slice(b"RFrf");
    body.extend_from_slice(&60u32.to_le_bytes());
    body.extend_from_slice(&[127, 0, 0, 1]);
    body.push(name.len() as u8);
    body.extend_from_slice(name);
    let mut pkt = vec![0x00, 0x08];
    pkt.extend_from_slice(&(body.len() as u16).to_le_bytes());
    pkt.extend_from_slice(&body);
    s.write_all(&pkt).unwrap_or_else(|e| fail(2, format!("envoi authserver : {e}")));

    let head = read_exact(&mut s, 3);
    if head[2] != 0 {
        fail(2, format!("refus d'authserver au défi (code {}) : compte inconnu ou banni ?", head[2]));
    }
    let b_bytes = read_exact(&mut s, 32);
    let g_len = read_exact(&mut s, 1)[0] as usize;
    let g_bytes = read_exact(&mut s, g_len);
    let n_len = read_exact(&mut s, 1)[0] as usize;
    let n_bytes = read_exact(&mut s, n_len);
    let salt = read_exact(&mut s, 32);
    let _version_challenge = read_exact(&mut s, 16);
    let security = read_exact(&mut s, 1)[0];
    if security != 0 {
        fail(2, format!("sécurité de compte demandée (drapeaux {security}) : non gérée par le client de test"));
    }

    let n = BigUint::from_bytes_le(&n_bytes);
    if n != BigUint::parse_bytes(N_HEX.as_bytes(), 16).unwrap() {
        fail(2, "module N inattendu");
    }
    let g = BigUint::from_bytes_le(&g_bytes);
    let b = BigUint::from_bytes_le(&b_bytes);
    let k = BigUint::from(3u32);

    let a_priv = BigUint::from_bytes_le(&rand::random::<[u8; 19]>());
    let a_pub = g.modpow(&a_priv, &n);
    let a_le = le_bytes(&a_pub, 32);

    let inner = sha1(&[format!("{}:{}", args.account, args.password).as_bytes()]);
    let x = BigUint::from_bytes_le(&sha1(&[&salt, &inner]));
    let u = BigUint::from_bytes_le(&sha1(&[&a_le, &b_bytes]));
    let gx = g.modpow(&x, &n);
    let base = (&b + &k * &n - (&k * gx) % &n) % &n;
    let s_val = base.modpow(&(&a_priv + &u * &x), &n);
    let s_le = le_bytes(&s_val, 32);
    let even: Vec<u8> = s_le.iter().step_by(2).copied().collect();
    let odd: Vec<u8> = s_le.iter().skip(1).step_by(2).copied().collect();
    let (h1, h2) = (sha1(&[&even]), sha1(&[&odd]));
    let mut key = [0u8; 40];
    for i in 0..20 {
        key[2 * i] = h1[i];
        key[2 * i + 1] = h2[i];
    }
    let hn = sha1(&[&n_bytes]);
    let hg = sha1(&[&g_bytes]);
    let mut nxg = [0u8; 20];
    for i in 0..20 {
        nxg[i] = hn[i] ^ hg[i];
    }
    let m1 = sha1(&[&nxg, &sha1(&[name]), &salt, &a_le, &b_bytes, &key]);

    // AUTH_LOGON_PROOF
    let mut proof = vec![0x01];
    proof.extend_from_slice(&a_le);
    proof.extend_from_slice(&m1);
    proof.extend_from_slice(&[0u8; 20]);
    proof.extend_from_slice(&[0, 0]);
    s.write_all(&proof).unwrap_or_else(|e| fail(2, format!("envoi authserver : {e}")));
    let ph = read_exact(&mut s, 2);
    if ph[1] != 0 {
        fail(2, format!("mot de passe refusé par authserver (code {})", ph[1]));
    }
    let m2 = read_exact(&mut s, 20);
    let _flags = read_exact(&mut s, 4 + 4 + 2);
    if m2 != sha1(&[&a_le, &m1, &key]) {
        fail(2, "preuve du serveur invalide");
    }
    event(format!("realm_auth_ok account={}", args.account));

    // REALM_LIST (3.x : nombre de royaumes sur 16 bits, octet de verrou, identifiant du royaume)
    s.write_all(&[0x10, 0, 0, 0, 0]).unwrap_or_else(|e| fail(2, format!("envoi authserver : {e}")));
    let rh = read_exact(&mut s, 3);
    let size = u16::from_le_bytes([rh[1], rh[2]]) as usize;
    let data = read_exact(&mut s, size);
    let count = u16::from_le_bytes([data[4], data[5]]);
    if count == 0 {
        fail(2, "aucun royaume");
    }
    let mut p = 6usize;
    let cstr = |p: &mut usize| -> String {
        let start = *p;
        while data[*p] != 0 {
            *p += 1;
        }
        let s = String::from_utf8_lossy(&data[start..*p]).into_owned();
        *p += 1;
        s
    };
    let flags = data[p + 2];
    p += 3; // type, verrou, drapeaux
    let realm_name = cstr(&mut p);
    let world_addr = cstr(&mut p);
    p += 4 + 1 + 1; // population, personnages, fuseau
    let realm_id = data[p];
    let _ = flags;
    event(format!("realm name=\"{realm_name}\" address={world_addr} id={realm_id}"));
    RealmLogin { key, world_addr, realm_id }
}

// ------------------------------------------------------------------ monde

struct World {
    s: TcpStream,
    enc: Option<Rc4>,
    /// Entrée de l'objet recherché dans les mises à jour d'objets, et guid trouvé (attribué par la carte au
    /// chargement : différent du numéro d'apparition de la base dans AzerothCore)
    want_go_entry: Option<u32>,
    /// Plusieurs apparitions de la même entrée peuvent être en vue (deux autels à Comté-du-Nord dans la base Sylvania)
    found_gos: Vec<u64>,
}

struct Packet {
    opcode: u16,
    body: Vec<u8>,
}

impl World {
    /// En-tête client : taille (2 octets, gros-boutiste, opcode compris) + opcode (4 octets), chiffré après l'authentification.
    fn send(&mut self, opcode: u32, body: &[u8]) {
        let size = (body.len() + 4) as u16;
        let mut head = vec![(size >> 8) as u8, size as u8];
        head.extend_from_slice(&opcode.to_le_bytes());
        if let Some(c) = self.enc.as_mut() {
            c.apply(&mut head);
        }
        let mut all = head;
        all.extend_from_slice(body);
        if let Err(e) = self.s.write_all(&all) {
            fail(5, format!("connexion au monde perdue à l'envoi : {e}"));
        }
    }
}

/// Lecture des paquets du serveur sur un fil dédié. Le défi arrive en clair ; ensuite les en-têtes sont chiffrés
/// (taille sur 2 octets, ou 3 si le bit de poids fort du premier octet est levé, puis opcode sur 2 octets).
fn spawn_reader(mut s: TcpStream, key: [u8; 40], tx: mpsc::Sender<Option<Packet>>) {
    std::thread::spawn(move || {
        let mut dec: Option<Rc4> = None;
        loop {
            let mut first = [0u8; 1];
            if s.read_exact(&mut first).is_err() {
                let _ = tx.send(None);
                return;
            }
            if let Some(d) = dec.as_mut() {
                d.apply(&mut first);
            }
            let large = first[0] & 0x80 != 0 && dec.is_some();
            let mut rest = vec![0u8; if large { 4 } else { 3 }];
            if s.read_exact(&mut rest).is_err() {
                let _ = tx.send(None);
                return;
            }
            if let Some(d) = dec.as_mut() {
                d.apply(&mut rest);
            }
            let (size, opcode) = if large {
                ((((first[0] & 0x7F) as usize) << 16) | ((rest[0] as usize) << 8) | rest[1] as usize, u16::from_le_bytes([rest[2], rest[3]]))
            } else {
                (((first[0] as usize) << 8) | rest[0] as usize, u16::from_le_bytes([rest[1], rest[2]]))
            };
            let mut body = vec![0u8; size.saturating_sub(2)];
            if s.read_exact(&mut body).is_err() {
                let _ = tx.send(None);
                return;
            }
            if opcode == SMSG_AUTH_CHALLENGE && dec.is_none() {
                dec = Some(Rc4::new(&hmac_sha1(&SERVER_ENCRYPTION_KEY, &key)));
            }
            if tx.send(Some(Packet { opcode, body })).is_err() {
                return;
            }
        }
    });
}

/// Informations d'addons (3.3.5a) : taille décompressée + zlib(nombre d'addons, heure).
fn addon_info() -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(&0u32.to_le_bytes());
    raw.extend_from_slice(&0u32.to_le_bytes());
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw).unwrap();
    let packed = z.finish().unwrap();
    let mut out = (raw.len() as u32).to_le_bytes().to_vec();
    out.extend_from_slice(&packed);
    out
}

fn recv(rx: &mpsc::Receiver<Option<Packet>>, timeout: Duration) -> Option<Packet> {
    match rx.recv_timeout(timeout) {
        Ok(Some(p)) => Some(p),
        Ok(None) => fail(5, "connexion au monde fermée par le serveur"),
        Err(_) => None,
    }
}

/// Attend un des opcodes ; répond au passage aux demandes de synchronisation d'horloge.
fn wait_for(w: &mut World, rx: &mpsc::Receiver<Option<Packet>>, opcodes: &[u16], timeout: Duration, what: &str, code: i32) -> Packet {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if let Some(p) = recv(rx, deadline - Instant::now()) {
            if opcodes.contains(&p.opcode) {
                return p;
            }
            handle_misc(w, &p);
        }
    }
    fail(code, format!("délai dépassé en attendant {what}"));
}

/// Journalise un message de discussion (système, dire, groupe, chuchotement) ; renvoie vrai pour un chuchotement reçu.
fn log_chat(p: &Packet) -> bool {
    if p.opcode != SMSG_MESSAGECHAT {
        return false;
    }
    if let Some((t, g, text)) = parse_chat(&p.body) {
        if t as u32 == CHAT_MSG_WHISPER || t as u32 == CHAT_MSG_SAY || t == 0x02 || t == 0x00 {
            event(format!("chat type={t} from={g} text={text:?}"));
            return t as u32 == CHAT_MSG_WHISPER;
        }
    }
    false
}

fn handle_misc(w: &mut World, p: &Packet) {
    log_chat(p);
    // .gm fly on/off : le serveur autorise ou retire le vol au personnage.
    if p.opcode == SMSG_MOVE_SET_CAN_FLY {
        event("can_fly on");
    } else if p.opcode == SMSG_MOVE_UNSET_CAN_FLY {
        event("can_fly off");
    }
    if let Some(entry) = w.want_go_entry {
        let data = match p.opcode {
            SMSG_UPDATE_OBJECT => Some(p.body.clone()),
            SMSG_COMPRESSED_UPDATE_OBJECT if p.body.len() > 4 => {
                let mut out = Vec::new();
                std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(&p.body[4..]), &mut out).ok().map(|_| out)
            }
            _ => None,
        };
        for g in data.map(|d| find_gameobject_guids(&d, entry)).unwrap_or_default() {
            if !w.found_gos.contains(&g) {
                event(format!("gameobject_seen entry={entry} guid=0x{g:016X}"));
                w.found_gos.push(g);
            }
        }
    }
    // Téléportation proche (.go xyz) : la position du personnage n'est mise à jour par le serveur qu'après cet accusé
    // (WorldSession::HandleMoveTeleportAck : guid compacté, compteur, horodatage).
    if p.opcode == MSG_MOVE_TELEPORT_ACK && !p.body.is_empty() {
        let len = 1 + p.body[0].count_ones() as usize;
        if p.body.len() >= len + 4 {
            let mut b = p.body[..len + 4].to_vec();
            let ticks = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u32).unwrap_or(0);
            b.extend_from_slice(&ticks.to_le_bytes());
            w.send(MSG_MOVE_TELEPORT_ACK as u32, &b);
            event("teleport_ack");
        }
    }
    // Changement de carte (.tele, .go xyz <carte>, entrée d'instance) : SMSG_NEW_WORLD (carte, x, y, z, o) puis accusé
    // MSG_MOVE_WORLDPORT_ACK sans contenu (WorldSession::HandleMoveWorldportAck). Refus : SMSG_TRANSFER_ABORTED
    // (carte, raison : 1 instance pleine, 3 difficulté indisponible…). Ajouté le 2026-12-31 (test du sanctum Rubis).
    if p.opcode == SMSG_NEW_WORLD && p.body.len() >= 20 {
        let map = u32::from_le_bytes(p.body[0..4].try_into().unwrap());
        let f = |o: usize| f32::from_le_bytes(p.body[o..o + 4].try_into().unwrap());
        event(format!("new_world map={map} x={:.1} y={:.1} z={:.1}", f(4), f(8), f(12)));
        w.send(MSG_MOVE_WORLDPORT_ACK, &[]);
        event("worldport_ack");
    } else if p.opcode == SMSG_TRANSFER_ABORTED && p.body.len() >= 5 {
        let map = u32::from_le_bytes(p.body[0..4].try_into().unwrap());
        event(format!("transfer_aborted map={map} reason={}", p.body[4]));
    } else if p.opcode == SMSG_TRANSFER_PENDING && p.body.len() >= 4 {
        event(format!("transfer_pending map={}", u32::from_le_bytes(p.body[0..4].try_into().unwrap())));
    }
    if p.opcode == SMSG_TIME_SYNC_REQ && p.body.len() >= 4 {
        let mut b = p.body[0..4].to_vec();
        let ticks = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u32).unwrap_or(0);
        b.extend_from_slice(&ticks.to_le_bytes());
        w.send(CMSG_TIME_SYNC_RESP, &b);
    }
}

fn cstring(b: &[u8], p: &mut usize) -> String {
    let start = *p;
    while *p < b.len() && b[*p] != 0 {
        *p += 1;
    }
    let s = String::from_utf8_lossy(&b[start..*p]).into_owned();
    *p += 1;
    s
}

/// Liste des personnages (Player::BuildEnumData d'AzerothCore) : (guid, nom).
fn parse_char_enum(b: &[u8]) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    let count = b[0];
    let mut p = 1;
    for _ in 0..count {
        let guid = u64::from_le_bytes(b[p..p + 8].try_into().unwrap());
        p += 8;
        let name = cstring(b, &mut p);
        // race, classe, sexe ; peau, visage, coiffure, couleur, pilosité ; niveau ; zone, carte, x, y, z ; guilde ;
        // drapeaux ; personnalisation ; première connexion ; familier (3 × u32) ; 23 emplacements × (u32, u8, u32)
        p += 3 + 5 + 1 + 4 + 4 + 12 + 4 + 4 + 4 + 1 + 12 + 23 * 9;
        out.push((guid, name));
    }
    out
}

/// Dialogue (SMSG_GOSSIP_MESSAGE 3.3.5a) : guid, menu et options (numéro, texte).
fn parse_gossip(b: &[u8]) -> Option<(u64, u32, Vec<(u32, String)>)> {
    let rd32 = |p: usize| -> Option<u32> { Some(u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?)) };
    let guid = u64::from_le_bytes(b.get(0..8)?.try_into().ok()?);
    let menu = rd32(8)?;
    let count = rd32(16)?;
    let mut p = 20;
    let mut options = Vec::new();
    for _ in 0..count {
        let index = rd32(p)?;
        p += 4 + 1 + 1 + 4; // numéro, icône, code demandé, prix de la boîte
        let text = cstring(b, &mut p);
        cstring(b, &mut p); // texte de confirmation
        options.push((index, text));
    }
    Some((guid, menu, options))
}

/// Premier guid compacté d'objet de l'entrée donnée dans une mise à jour d'objets : octets 3 à 7 du guid = entrée sur
/// 24 bits puis HighGuid::GameObject (0xF110) ; les octets bas (numéro) nuls sont omis par le compactage.
fn find_gameobject_guids(d: &[u8], entry: u32) -> Vec<u64> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some((g, next)) = find_gameobject_guid_from(d, entry, i) {
        if !out.contains(&g) {
            out.push(g);
        }
        i = next;
    }
    out
}

fn find_gameobject_guid_from(d: &[u8], entry: u32, from: usize) -> Option<(u64, usize)> {
    let tail = [entry as u8, (entry >> 8) as u8, (entry >> 16) as u8, 0x10, 0xF1];
    for i in from.max(1)..d.len().saturating_sub(4) {
        if d[i..i + 5] != tail {
            continue;
        }
        for k in 0..=3usize {
            let Some(m) = i.checked_sub(k + 1) else { break };
            let mask = d[m];
            if mask & 0xF8 != 0xF8 || (mask & 0x07).count_ones() as usize != k {
                continue;
            }
            let mut low = [0u8; 3];
            let mut j = m + 1;
            for (bit, b) in low.iter_mut().enumerate() {
                if mask & (1 << bit) != 0 {
                    *b = d[j];
                    j += 1;
                }
            }
            let mut raw = [0u8; 8];
            raw[..3].copy_from_slice(&low);
            raw[3..].copy_from_slice(&tail);
            return Some((u64::from_le_bytes(raw), i + 5));
        }
    }
    None
}

/// Laisse passer les messages du serveur pendant `d` (accusés de téléportation, discussion journalisée).
fn pump(w: &mut World, rx: &mpsc::Receiver<Option<Packet>>, d: Duration) {
    let deadline = Instant::now() + d;
    while Instant::now() < deadline {
        if let Some(p) = recv(rx, deadline - Instant::now()) {
            handle_misc(w, &p);
        }
    }
}

/// Message du serveur (ChatHandler::BuildChatPacket) : (type, guid de l'émetteur, texte).
fn parse_chat(b: &[u8]) -> Option<(u8, u64, String)> {
    let t = *b.first()?;
    let mut p = 5;
    let rd64 = |p: &mut usize| -> Option<u64> {
        let v = u64::from_le_bytes(b.get(*p..*p + 8)?.try_into().ok()?);
        *p += 8;
        Some(v)
    };
    let sender = rd64(&mut p)?;
    p += 4; // drapeaux
    match t {
        // créatures : longueur + nom de l'émetteur, puis destinataire
        0x0C..=0x0F | 0x29 | 0x2A | 0x35 => {
            let l = u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?) as usize;
            p += 4 + l;
            rd64(&mut p)?;
        }
        0x11 => {
            cstring(b, &mut p);
            rd64(&mut p)?;
        }
        _ => {
            rd64(&mut p)?;
        }
    }
    p += 4; // longueur du texte
    Some((t, sender, cstring(b, &mut p)))
}

fn chat(w: &mut World, kind: u32, lang: u32, target: Option<&str>, text: &str) {
    let mut body = kind.to_le_bytes().to_vec();
    body.extend_from_slice(&lang.to_le_bytes());
    if let Some(t) = target {
        body.extend_from_slice(t.as_bytes());
        body.push(0);
    }
    body.extend_from_slice(text.as_bytes());
    body.push(0);
    w.send(CMSG_MESSAGECHAT, &body);
}

fn main() {
    let args = parse_args();
    let login = realm_login(&args);

    let addr = args.world_override.clone().unwrap_or_else(|| login.world_addr.clone());
    let s = TcpStream::connect(&addr).unwrap_or_else(|e| fail(3, format!("connexion au monde {addr} : {e}")));
    let _ = s.set_nodelay(true);
    let (tx, rx) = mpsc::channel();
    spawn_reader(s.try_clone().unwrap(), login.key, tx);
    let mut w = World { s, enc: None, want_go_entry: None, found_gos: Vec::new() };

    let ch = wait_for(&mut w, &rx, &[SMSG_AUTH_CHALLENGE], Duration::from_secs(15), "le défi du monde", 3);
    let server_seed = ch.body.get(4..8).unwrap_or_else(|| fail(3, "défi du monde invalide")).to_vec();
    let client_seed: [u8; 4] = rand::random();
    let digest = sha1(&[args.account.as_bytes(), &[0, 0, 0, 0], &client_seed, &server_seed, &login.key]);
    let mut body = (BUILD as u32).to_le_bytes().to_vec();
    body.extend_from_slice(&0u32.to_le_bytes()); // LoginServerID
    body.extend_from_slice(args.account.as_bytes());
    body.push(0);
    body.extend_from_slice(&0u32.to_le_bytes()); // LoginServerType
    body.extend_from_slice(&client_seed);
    body.extend_from_slice(&0u32.to_le_bytes()); // RegionID
    body.extend_from_slice(&0u32.to_le_bytes()); // BattlegroupID
    body.extend_from_slice(&(login.realm_id as u32).to_le_bytes());
    body.extend_from_slice(&0u64.to_le_bytes()); // DosResponse
    body.extend_from_slice(&digest);
    body.extend_from_slice(&addon_info());
    w.send(CMSG_AUTH_SESSION, &body);
    w.enc = Some(Rc4::new(&hmac_sha1(&SERVER_DECRYPTION_KEY, &login.key)));

    // Une session refusée est fermée par le serveur : la fermeture vaut refus si aucune réponse n'est venue.
    let r = match rx.recv_timeout(Duration::from_secs(20)) {
        Ok(Some(p)) if p.opcode == SMSG_AUTH_RESPONSE => p,
        Ok(Some(p)) => {
            handle_misc(&mut w, &p);
            wait_for(&mut w, &rx, &[SMSG_AUTH_RESPONSE], Duration::from_secs(20), "la réponse d'authentification du monde", 3)
        }
        Ok(None) => fail(7, "session du monde fermée par le serveur sans réponse (session refusée)"),
        Err(_) => fail(3, "délai dépassé en attendant la réponse d'authentification du monde"),
    };
    match r.body.first().copied() {
        Some(AUTH_OK) => {}
        Some(AUTH_ALREADY_ONLINE) => fail(7, "session du monde refusée : compte déjà connecté (AUTH_ALREADY_ONLINE)"),
        c => fail(3, format!("session du monde refusée (code 0x{:02X})", c.unwrap_or(0))),
    }
    event("world_auth_ok");

    // Personnage : créé s'il n'existe pas, puis connecté.
    w.send(CMSG_CHAR_ENUM, &[]);
    let e = wait_for(&mut w, &rx, &[SMSG_CHAR_ENUM], Duration::from_secs(15), "la liste des personnages", 4);
    let mut chars = parse_char_enum(&e.body);
    let wanted = args.character.to_ascii_lowercase();
    if !chars.iter().any(|(_, n)| n.to_ascii_lowercase() == wanted) {
        let mut b = args.character.as_bytes().to_vec();
        b.push(0);
        b.extend_from_slice(&[args.race, args.class, 0, 0, 0, 0, 0, 0, 0]);
        w.send(CMSG_CHAR_CREATE, &b);
        let c = wait_for(&mut w, &rx, &[SMSG_CHAR_CREATE], Duration::from_secs(15), "la création du personnage", 4);
        if c.body.first() != Some(&CHAR_CREATE_SUCCESS) {
            fail(4, format!("création du personnage {} refusée (code 0x{:02X})", args.character, c.body.first().copied().unwrap_or(0)));
        }
        event(format!("char_created name={}", args.character));
        w.send(CMSG_CHAR_ENUM, &[]);
        let e = wait_for(&mut w, &rx, &[SMSG_CHAR_ENUM], Duration::from_secs(15), "la liste des personnages", 4);
        chars = parse_char_enum(&e.body);
    }
    let guid = chars.iter().find(|(_, n)| n.to_ascii_lowercase() == wanted).map(|(g, _)| *g).unwrap_or_else(|| fail(4, "personnage introuvable après création"));
    w.send(CMSG_PLAYER_LOGIN, &guid.to_le_bytes());
    let l = wait_for(&mut w, &rx, &[SMSG_LOGIN_VERIFY_WORLD, SMSG_CHARACTER_LOGIN_FAILED], Duration::from_secs(60), "l'entrée dans le monde", 4);
    if l.opcode == SMSG_CHARACTER_LOGIN_FAILED {
        fail(4, format!("connexion du personnage refusée (code {})", l.body.first().copied().unwrap_or(0)));
    }
    event(format!("in_world name={} guid={guid}", args.character));

    if args.afk {
        chat(&mut w, CHAT_MSG_AFK, args.lang, None, "");
        event("afk_set");
    }
    w.want_go_entry = args.gossip_go.as_ref().map(|g| g.0);
    for t in &args.says {
        chat(&mut w, CHAT_MSG_SAY, args.lang, None, t);
        pump(&mut w, &rx, Duration::from_millis(1500));
    }
    if let Some((entry, _spawn, wanted)) = &args.gossip_go {
        pump(&mut w, &rx, Duration::from_secs(3));
        if w.found_gos.is_empty() {
            fail(8, format!("aucun objet d'entrée {entry} reçu du serveur à proximité"));
        }
        // Le serveur ignore en silence un objet hors de portée : chaque apparition reçue est essayée.
        let mut gossip = None;
        for go in w.found_gos.clone() {
            w.send(CMSG_GAMEOBJ_USE, &go.to_le_bytes());
            event(format!("gameobject_use guid=0x{go:016X}"));
            let deadline = Instant::now() + Duration::from_secs(4);
            while gossip.is_none() && Instant::now() < deadline {
                if let Some(p) = recv(&rx, Duration::from_millis(300)) {
                    if p.opcode == SMSG_GOSSIP_MESSAGE { gossip = Some(p) } else { handle_misc(&mut w, &p) }
                }
            }
            if gossip.is_some() {
                break;
            }
        }
        let g = gossip.unwrap_or_else(|| fail(8, "aucun dialogue : aucun objet à portée"));
        let (gguid, menu, options) = parse_gossip(&g.body).unwrap_or_else(|| fail(8, "dialogue illisible"));
        for (i, t) in &options {
            event(format!("gossip_option index={i} text={t:?}"));
        }
        let Some((index, text)) = options.iter().find(|(_, t)| t.contains(wanted.as_str())) else {
            fail(8, format!("aucune option du dialogue ne contient {wanted:?}"))
        };
        let mut b = gguid.to_le_bytes().to_vec();
        b.extend_from_slice(&menu.to_le_bytes());
        b.extend_from_slice(&index.to_le_bytes());
        w.send(CMSG_GOSSIP_SELECT_OPTION, &b);
        event(format!("gossip_selected index={index} text={text:?}"));
        pump(&mut w, &rx, Duration::from_secs(2));
    }
    for t in &args.after_says {
        chat(&mut w, CHAT_MSG_SAY, args.lang, None, t);
        pump(&mut w, &rx, Duration::from_millis(1500));
    }
    if let Some((target, text)) = &args.whisper {
        chat(&mut w, CHAT_MSG_WHISPER, args.lang, Some(target), text);
        event(format!("whisper_sent to={target}"));
    }
    // Ce que fait le client après une longue absence : il demande lui-même la déconnexion.
    if args.logout_while_afk {
        std::thread::sleep(Duration::from_secs(2));
        w.send(CMSG_LOGOUT_REQUEST, &[]);
        let r = wait_for(&mut w, &rx, &[SMSG_LOGOUT_RESPONSE], Duration::from_secs(15), "la réponse à la demande de déconnexion", 5);
        let reason = r.body.get(0..4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).unwrap_or(0);
        event(format!("logout_response reason={reason}"));
        if reason == 0 {
            wait_for(&mut w, &rx, &[SMSG_LOGOUT_COMPLETE], Duration::from_secs(30), "la fin de la déconnexion", 5);
            event("logout_complete");
            return;
        }
    }

    // Présence : ping toutes les 30 s comme le vrai client ; tout message reçu est journalisé.
    let start = Instant::now();
    let mut last_ping = Instant::now();
    let mut seq = 1u32;
    let mut got_reply = false;
    while start.elapsed() < Duration::from_secs(args.stay) {
        if last_ping.elapsed() >= Duration::from_secs(30) {
            let mut b = seq.to_le_bytes().to_vec();
            b.extend_from_slice(&50u32.to_le_bytes());
            w.send(CMSG_PING, &b);
            seq += 1;
            last_ping = Instant::now();
        }
        let Some(p) = recv(&rx, Duration::from_millis(500)) else { continue };
        match p.opcode {
            SMSG_LOGOUT_COMPLETE => fail(5, "déconnecté du monde par le serveur (retour à la sélection des personnages)"),
            SMSG_MESSAGECHAT => {
                if log_chat(&p) && args.expect_reply_from.is_some() {
                    got_reply = true;
                }
            }
            _ => handle_misc(&mut w, &p),
        }
    }
    event(format!("stayed seconds={}", args.stay));
    if args.expect_reply_from.is_some() && !got_reply {
        fail(6, "aucune réponse chuchotée reçue");
    }
    if args.drop {
        let _ = w.s.shutdown(std::net::Shutdown::Both);
        event("connection_dropped");
        return;
    }
    w.send(CMSG_LOGOUT_REQUEST, &[]);
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Some(p) = recv(&rx, Duration::from_millis(500)) {
            if p.opcode == SMSG_LOGOUT_COMPLETE {
                event("logout_complete");
                return;
            }
            handle_misc(&mut w, &p);
        }
    }
    event("logout_timeout");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_objet_retrouve() {
        // guid compacté : masque 0xFD (octet 1 nul omis), numéro 0x000005 + 0x07 << 16, entrée 254605, 0xF110
        let g = (HIGHGUID_GAMEOBJECT << 48) | (254605u64 << 24) | 0x070005;
        let raw = g.to_le_bytes();
        let mut d = vec![0x03, 0x01, 0xAA];
        d.push(0xFD);
        d.extend(raw.iter().enumerate().filter(|(i, b)| !(*i == 1 && **b == 0)).map(|(_, b)| *b));
        d.extend([0x05, 0x00]);
        d.extend([0xFF, 0x09, 0x08, 0x07, 0x8D, 0xE2, 0x03, 0x10, 0xF1]);
        let g2 = (HIGHGUID_GAMEOBJECT << 48) | (254605u64 << 24) | 0x070809;
        assert_eq!(find_gameobject_guids(&d, 254605), vec![g, g2]);
        assert!(find_gameobject_guids(&d, 254606).is_empty());
    }

    #[test]
    fn rc4_vecteur_connu() {
        // RFC 6229, clé 0x0102030405 : octets 1024 à 1039 du flux (les 1024 premiers sont jetés par Rc4::new).
        let mut r = Rc4::new(&[1, 2, 3, 4, 5]);
        let mut z = [0u8; 16];
        r.apply(&mut z);
        assert_eq!(z, [0x30, 0xab, 0xbc, 0xc7, 0xc2, 0x0b, 0x01, 0x60, 0x9f, 0x23, 0xee, 0x2d, 0x5f, 0x6b, 0xb7, 0xdf]);
    }

    #[test]
    fn hmac_sha1_rfc2202() {
        let mac = hmac_sha1(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(mac.iter().map(|b| format!("{b:02x}")).collect::<String>(), "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79");
    }
}
