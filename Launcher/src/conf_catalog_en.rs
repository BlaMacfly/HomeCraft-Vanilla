//! Traduction anglaise du catalogue de réglages (`conf_catalog`) : libellé et aide par clé, groupes et choix.
//! Une clé absente garde son texte français (test `toutes_les_cles_traduites`).

use crate::conf_catalog::Opt;
use crate::i18n::is_en;

const OPTS: &[(&str, &str, &str)] = &[
    // PlayerBots
    ("AiPlayerbot.RandomBotMinLevel", "Minimum bot level", "Bots are created and teleported to zones of their level."),
    ("AiPlayerbot.RandomBotMaxLevel", "Maximum bot level", ""),
    ("AiPlayerbot.RandomBotMaps", "Maps where the bots live", "Comma-separated map ids: 0 Eastern Kingdoms, 1 Kalimdor, 530 Outland, 571 Northrend."),
    ("AiPlayerbot.AutoDoQuests", "Bots do quests", "They accept and turn in quests of their level, like players."),
    ("AiPlayerbot.RandomBotJoinLfg", "Bots queue for the Dungeon Finder", "Lets the game's tool fill a dungeon group with bots."),
    ("AiPlayerbot.RandomBotJoinBG", "Bots join battlegrounds", ""),
    ("AiPlayerbot.RandomBotAutoJoinBG", "Bots start battlegrounds on their own", "Otherwise they only queue to fill a player's queue."),
    ("AiPlayerbot.RandomBotTalk", "Bots talk in the channels", ""),
    ("AiPlayerbot.RandomBotEmote", "Bots use emotes", ""),
    ("AiPlayerbot.EnableBroadcasts", "Bot announcements (quests done, levels…)", ""),
    ("AiPlayerbot.RandomBotShowHelmet", "Visible helmets", ""),
    ("AiPlayerbot.RandomBotShowCloak", "Visible cloaks", ""),
    ("AiPlayerbot.RandomBotGuildCount", "Bot guilds created", ""),
    ("AiPlayerbot.EnablePeriodicOnlineOffline", "Periodic logins and logouts", "Simulates players coming and going."),
    ("AiPlayerbot.MaxAddedBots", "Maximum number of invited bots", "Random bots you can invite into your group or raid."),
    ("AiPlayerbot.SelfBotLevel", "AI control of your own character (.playerbots self)", "0 disabled, 1 GMs only, 2 everyone."),
    ("AiPlayerbot.AllowGuildBots", "Invite the bots of your guild", ""),
    ("AiPlayerbot.SyncQuestWithPlayer", "Companions take the same quests as you", ""),
    ("AiPlayerbot.AutoPickReward", "Automatic choice of quest rewards", "yes = always, no = never, ask = ask the player."),
    ("AiPlayerbot.AutoEquipUpgradeLoot", "Companions equip better loot", ""),
    ("AiPlayerbot.AutoLearnTrainerSpells", "Automatic learning of trainer spells", ""),
    ("AiPlayerbot.SummonAtInnkeepersEnabled", "Bots summoned at innkeepers", ""),
    ("AiPlayerbot.BotActiveAlone", "Bot activity with no player nearby (%)", "100 = bots act everywhere, all the time; lower = less CPU load."),
    ("AiPlayerbot.RandomBotsPerInterval", "Bots processed per interval", ""),
    ("AiPlayerbot.EnableGreet", "Bots greet at login", ""),
    // World rules
    ("GameType", "Realm type", "Normal: no unwanted PvP."),
    ("Expansion", "Active expansion", "2 = Wrath of the Lich King (full)."),
    ("MaxPlayerLevel", "Maximum level", ""),
    ("StartPlayerLevel", "Level of new characters", ""),
    ("StartHeroicPlayerLevel", "Level of new death knights", ""),
    ("StartPlayerMoney", "Starting money (copper coins)", "10000 = 1 gold coin."),
    ("SkipCinematics", "Introduction cinematic", ""),
    ("CharactersPerRealm", "Characters per realm", ""),
    ("Instance.IgnoreLevel", "Ignore the level required by instances", ""),
    ("Instance.ResetTimeHour", "Raid reset hour", "Local time (0-23)."),
    ("Quests.LowLevelHideDiff", "Hide quests too low (level gap)", "-1 = never."),
    ("Quests.HighLevelHideDiff", "Hide quests too high (level gap)", "-1 = never."),
    ("Quests.IgnoreRaid", "Allow raid quests in a normal group", "Useful solo with companions."),
    ("MaxPrimaryTradeSkill", "Maximum primary professions", ""),
    ("MinPetitionSigns", "Signatures needed to found a guild", "0 lets you create a guild alone."),
    ("DungeonFinder.OptionsMask", "Dungeon Finder", "AzerothCore option mask: 1 enabled, 2 on arrival, 4 teleport. 5 = enabled + teleport (default)."),
    // Experience
    ("Rate.XP.Kill", "Experience from kills", "Multiplier. 1 = official rules."),
    ("Rate.XP.Quest", "Experience from quests", ""),
    ("Rate.XP.Explore", "Experience from exploration", ""),
    ("Rate.Rest.InGame", "Rest gained in game", ""),
    ("Rate.Rest.Offline.InTavernOrCity", "Rest offline in an inn or a city", ""),
    ("Rate.Rest.Offline.InWilderness", "Rest offline outdoors", ""),
    ("Rate.Talent", "Talent points", ""),
    ("Rate.Reputation.Gain", "Reputation gain", ""),
    ("Rate.Reputation.LowLevel.Kill", "Reputation from grey creatures", ""),
    ("Rate.Honor", "Honor points", ""),
    ("Rate.ArenaPoints", "Arena points", ""),
    ("SkillGain.Crafting", "Crafting profession progress", "Points gained per craft."),
    ("SkillGain.Gathering", "Gathering profession progress", ""),
    ("SkillGain.Weapon", "Weapon skill progress", ""),
    ("SkillGain.Defense", "Defense progress", ""),
    ("MaxGroupXPDistance", "Group experience sharing distance", "In meters."),
    // Loot and economy
    ("Rate.Drop.Item.Poor", "Loot: grey items", "Loot chance multipliers."),
    ("Rate.Drop.Item.Normal", "Loot: white items", ""),
    ("Rate.Drop.Item.Uncommon", "Loot: green items", ""),
    ("Rate.Drop.Item.Rare", "Loot: blue items", ""),
    ("Rate.Drop.Item.Epic", "Loot: epic items", ""),
    ("Rate.Drop.Item.Legendary", "Loot: legendary items", ""),
    ("Rate.Drop.Item.Referenced", "Loot: referenced tables", ""),
    ("Rate.Drop.Money", "Money found on creatures", ""),
    ("Rate.RewardBonusMoney", "Quest money at maximum level", ""),
    ("Rate.Auction.Time", "Auction duration", ""),
    ("Rate.Auction.Deposit", "Auction deposit", ""),
    ("Rate.Auction.Cut", "Auction house cut", ""),
    ("MailDeliveryDelay", "Mail delivery delay (seconds)", "3600 = 1 hour (official). 0 = immediate."),
    // Difficulty
    ("Rate.Creature.Normal.Damage", "Damage of normal creatures", "Multipliers. Solo with companions, 0.8 to 1.0 is comfortable."),
    ("Rate.Creature.Normal.HP", "Health of normal creatures", ""),
    ("Rate.Creature.Normal.SpellDamage", "Spell damage of normal creatures", ""),
    ("Rate.Creature.Elite.Elite.Damage", "Damage of elites", ""),
    ("Rate.Creature.Elite.Elite.HP", "Health of elites", ""),
    ("Rate.Creature.Elite.Elite.SpellDamage", "Spell damage of elites", ""),
    ("Rate.Creature.Elite.RAREELITE.HP", "Health of rare elites", ""),
    ("Rate.Creature.Elite.RAREELITE.Damage", "Damage of rare elites", ""),
    ("Rate.Creature.Elite.WORLDBOSS.HP", "Health of world bosses", ""),
    ("Rate.Creature.Elite.WORLDBOSS.Damage", "Damage of world bosses", ""),
    ("Rate.Creature.Aggro", "Aggro distance", "Aggro radius multiplier. 0 = creatures never attack on their own."),
    ("Rate.Damage.Fall", "Fall damage", ""),
    ("Death.SicknessLevel", "Level from which resurrection sickness applies", "11 = official. 81 = never."),
    ("Death.CorpseReclaimDelay.PvE", "Increasing corpse reclaim delay (PvE)", ""),
    ("Battleground.CastDeserter", "Deserter penalty when leaving a battleground", ""),
    ("DungeonFinder.CastDeserter", "Deserter penalty when leaving a random dungeon", ""),
    // Factions and social
    ("AllowTwoSide.Accounts", "Alliance and Horde on the same account", "Handy solo to try both factions."),
    ("AllowTwoSide.Interaction.Chat", "Chat between factions", ""),
    ("AllowTwoSide.Interaction.Channel", "Channels shared by both factions", ""),
    ("AllowTwoSide.Interaction.Group", "Mixed groups", ""),
    ("AllowTwoSide.Interaction.Guild", "Mixed guilds", ""),
    ("AllowTwoSide.Interaction.Auction", "Shared auction house", ""),
    ("AllowTwoSide.Interaction.Mail", "Mail between factions", ""),
    ("AllowTwoSide.WhoList", "/who shared by both factions (bots included)", "Enabled by HomeCraft: the /who list shows players and bots of both factions. Otherwise a player account only sees its own faction."),
    ("AllowTwoSide.AddFriend", "Friends from the other faction", ""),
    // Sessions
    ("HomeCraft.DisableAfkKick", "No logout for inactivity", "After a long absence (AFK), the client asks to log out by itself: the server refuses while the character is away, and it stays in the game. A really lost connection is still detected and cleaned up. To log out while away, leave the away mode first (/afk or a move). (HomeCraft: enabled; AzerothCore: disabled)"),
    ("HomeCraft.AllowMultipleSessionsPerAccount", "Several characters of one account at the same time (multiboxing)", "Open the game several times and log a different character of the same account in each. Without this option, logging in a second client disconnects the first one. (HomeCraft: enabled)"),
    ("HomeCraft.MaxSessionsPerAccount", "Simultaneous sessions per account", "Maximum number of clients connected at the same time on one account (1 to 10). Beyond that, the new connection is refused (that client is disconnected) without touching the others."),
    // Game master
    ("GM.LoginState", "GM mode at login", "“Disabled” is advised to play normally: the commands stay available, GM mode is turned on with .gm on."),
    ("GM.Visible", "GM visibility at login", ""),
    ("GM.Chat", "GM badge in the chat at login", ""),
    ("GM.AllowInvite", "Players can invite a GM into a group", ""),
    ("GM.AllowFriend", "Players can add a GM as a friend", ""),
    // Technical
    ("Visibility.Distance.Continents", "View distance outdoors", "In meters (45 to 333). Larger = more load."),
    ("Visibility.Distance.Instances", "View distance in instances", ""),
    ("Instance.UnloadDelay", "Unloading of empty instances (ms)", ""),
    ("Event.Announce", "Announce world events", ""),
    ("PreserveCustomChannels", "Keep custom chat channels", ""),
    ("MaxWhoListReturns", "Maximum /who results", "49 is the most the 3.3.5a client can show. Filter by name, level or zone to find a given bot."),
    ("PlayerSaveInterval", "Automatic character save (ms)", "HomeCraft: 120000 (2 minutes) instead of 900000 (15 minutes) to limit losses on an abrupt stop or a crash. The launcher also saves everything at each server stop."),
];

const GROUPS: &[(&str, &str)] = &[
    ("Bots aléatoires (peuplement du monde)", "Random bots (world population)"),
    ("Compagnons (.playerbots bot add)", "Companions (.playerbots bot add)"),
    ("Performance", "Performance"),
    ("Règles du monde", "World rules"),
    ("Expérience et progression", "Experience and progress"),
    ("Butin et économie", "Loot and economy"),
    ("Difficulté des créatures", "Creature difficulty"),
    ("Factions et social", "Factions and social"),
    ("Sessions", "Sessions"),
    ("Maître de jeu (compte GM)", "Game master (GM account)"),
    ("Technique", "Technical"),
];

const CHOICES: &[(&str, &str)] = &[
    ("Désactivé", "Disabled"),
    ("Comptes GM", "GM accounts"),
    ("Tous les joueurs", "All players"),
    ("Toujours", "Always"),
    ("Jamais", "Never"),
    ("Demander", "Ask"),
    ("Normal (JcE)", "Normal (PvE)"),
    ("JcJ", "PvP"),
    ("Jeu de rôle", "Role play"),
    ("Jeu de rôle JcJ", "Role play PvP"),
    ("Classic", "Classic"),
    ("Burning Crusade", "Burning Crusade"),
    ("Wrath of the Lich King", "Wrath of the Lich King"),
    ("Seulement au premier personnage de la race", "Only for the first character of the race"),
    ("Activé", "Enabled"),
    ("Dernier état enregistré", "Last saved state"),
    ("Invisible", "Invisible"),
    ("Visible", "Visible"),
];

pub fn label(o: &Opt) -> &'static str {
    if is_en() { OPTS.iter().find(|x| x.0 == o.key).map(|x| x.1).unwrap_or(o.label) } else { o.label }
}

pub fn help(o: &Opt) -> &'static str {
    if is_en() { OPTS.iter().find(|x| x.0 == o.key).map(|x| x.2).unwrap_or(o.help) } else { o.help }
}

pub fn group(g: &'static str) -> &'static str {
    if is_en() { GROUPS.iter().find(|x| x.0 == g).map(|x| x.1).unwrap_or(g) } else { g }
}

pub fn choice(c: &'static str) -> &'static str {
    if is_en() { CHOICES.iter().find(|x| x.0 == c).map(|x| x.1).unwrap_or(c) } else { c }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conf_catalog::{BOT_OPTIONS, Kind, WORLD_OPTIONS};

    #[test]
    fn toutes_les_cles_traduites() {
        for o in BOT_OPTIONS.iter().chain(WORLD_OPTIONS) {
            let t = OPTS.iter().find(|x| x.0 == o.key).unwrap_or_else(|| panic!("clé non traduite : {}", o.key));
            assert_eq!(t.2.is_empty(), o.help.is_empty(), "aide à traduire : {}", o.key);
            assert!(GROUPS.iter().any(|g| g.0 == o.group), "groupe non traduit : {}", o.group);
            if let Kind::Choice(c) = o.kind {
                for (_, l) in c {
                    assert!(CHOICES.iter().any(|x| x.0 == *l), "choix non traduit : {l}");
                }
            }
        }
    }
}
