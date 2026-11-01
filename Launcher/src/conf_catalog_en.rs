//! Traduction anglaise du catalogue de réglages (`conf_catalog`) : libellé et aide par clé, groupes et choix.
//! Une clé absente garde son texte français (test `toutes_les_cles_traduites`).

use crate::conf_catalog::Opt;
use crate::i18n::is_en;

const OPTS: &[(&str, &str, &str)] = &[
    ("AiPlayerbot.RandomBotAutologin", "Enable random bots", "Bot characters (RNDBOT… accounts) are created automatically, log in, quest, group and populate the world."),
    ("AiPlayerbot.MinRandomBots", "Minimum number of bots", "Module default: 1000. HomeCraft: 50, suited to a gaming PC. Each bot costs memory and CPU."),
    ("AiPlayerbot.MaxRandomBots", "Maximum number of bots", "The number of bot accounts is computed automatically (one account per 9 bots)."),
    ("AiPlayerbot.RandomBotLoginAtStartup", "Log all bots in at startup", "Otherwise they arrive gradually."),
    ("AiPlayerbot.RandomBotMinLevel", "Minimum bot level", ""),
    ("AiPlayerbot.RandomBotMaxLevel", "Maximum bot level", ""),
    ("AiPlayerbot.RandomBotMaxLevelChance", "Share of bots at maximum level", "0.15 = 15% of the bots at maximum level."),
    ("AiPlayerbot.AllowGuildBots", "Bot guilds", ""),
    ("AiPlayerbot.RandomBotGuildCount", "Number of bot guilds", ""),
    ("AiPlayerbot.DeleteRandomBotAccounts", "Delete all bots at next startup", "Resets the random bots (RNDBOT accounts and their characters). Turn it off afterwards."),
    ("AiPlayerbot.RandomBotJoinBG", "Bots in battlegrounds and arenas", "Random bots queue when a player is in the queue."),
    ("AiPlayerbot.RandomBotAutoJoinBG", "Bots start battlegrounds on their own", "Warsong Gulch and 2v2 arenas, if the server is not overloaded."),
    ("AiPlayerbot.RandomBotJoinLfg", "Bots in the looking-for-group tool", "Feature marked \"unfinished\" by the module."),
    ("AiPlayerbot.AutoEquipUpgradeLoot", "Bots equip better loot", ""),
    ("AiPlayerbot.AutoLearnTrainerSpells", "Bots learn trainer spells on their own", ""),
    ("AiPlayerbot.AutoLearnQuestSpells", "Bots learn quest spells", ""),
    ("AiPlayerbot.EnableGreet", "Bots greet", ""),
    ("AiPlayerbot.RandomGearLoweringChance", "Chance of lower gear", "0.15 = 15% of items below the optimal level."),
    ("AiPlayerbot.LevelCheck", "Maximum level gap to obey a player", "A random bot refuses orders and chat (AI included: \"You are too low level\") from a player whose level is lower than its own by more than this gap. 70 = never refuses. (HomeCraft: 70; module: 30)"),
    ("AiPlayerbot.BotAutologin", "Log your other characters in as bots", "When you log in, the other characters of your account log in as bots (/w commands)."),
    ("GameType", "Realm type", "Normal: no unwanted PvP. HomeCraft default: Normal (template: PvP)."),
    ("Motd", "Message of the day", "Shown in the chat at login."),
    ("MaxPlayerLevel", "Maximum level", "70 = The Burning Crusade."),
    ("StartPlayerLevel", "Level of new characters", ""),
    ("StartPlayerMoney", "Starting money (copper coins)", "10000 = 1 gold coin."),
    ("CharactersPerRealm", "Characters per realm", ""),
    ("MaxPrimaryTradeSkill", "Primary professions per character", ""),
    ("AlwaysMaxSkillForLevel", "Weapon skills always at maximum", ""),
    ("SkipCinematics", "Introduction cinematics", ""),
    ("ActivateWeather", "Weather", ""),
    ("Rate.XP.Kill", "Experience from monsters", "1 = official. 2 = twice as fast."),
    ("Rate.XP.Quest", "Experience from quests", ""),
    ("Rate.XP.Explore", "Exploration experience", ""),
    ("Rate.Rest.InGame", "Rest gained in game", ""),
    ("Rate.Rest.Offline.InTavernOrCity", "Rest offline in an inn or a city", ""),
    ("Rate.Rest.Offline.InWilderness", "Rest offline in the wilderness", ""),
    ("Rate.Reputation.Gain", "Reputation gain", "Useful for the Outland factions (heroic dungeon keys)."),
    ("Rate.Honor", "Honor gain", ""),
    ("Rate.Talent", "Talent points", ""),
    ("SkillGain.Crafting", "Crafting profession gain", "Points gained per success."),
    ("SkillGain.Gathering", "Gathering profession gain", ""),
    ("SkillGain.Weapon", "Weapon skill gain", ""),
    ("SkillGain.Defense", "Defense skill gain", ""),
    ("Rate.Skill.Discovery", "Recipe discovery", ""),
    ("Rate.Drop.Money", "Money looted", ""),
    ("Rate.Drop.Item.Poor", "Poor items (grey)", ""),
    ("Rate.Drop.Item.Normal", "Common items (white)", ""),
    ("Rate.Drop.Item.Uncommon", "Uncommon items (green)", ""),
    ("Rate.Drop.Item.Rare", "Rare items (blue)", ""),
    ("Rate.Drop.Item.Epic", "Epic items (purple)", ""),
    ("Rate.Drop.Item.Legendary", "Legendary items (orange)", ""),
    ("Rate.Mining.Amount", "Amount mined per vein", ""),
    ("Rate.Creature.Normal.HP", "Health of normal creatures", ""),
    ("Rate.Creature.Normal.Damage", "Damage of normal creatures", ""),
    ("Rate.Creature.Elite.Elite.HP", "Health of elites", "Also applies to dungeon bosses: lower it to do them with few companions."),
    ("Rate.Creature.Elite.Elite.Damage", "Damage of elites", ""),
    ("Rate.Creature.Elite.Elite.SpellDamage", "Spell damage of elites", ""),
    ("Rate.Creature.Elite.RAREELITE.HP", "Health of rare elites", ""),
    ("Rate.Creature.Elite.RAREELITE.Damage", "Damage of rare elites", ""),
    ("Rate.Creature.Elite.WORLDBOSS.HP", "Health of world bosses", ""),
    ("Rate.Creature.Elite.WORLDBOSS.Damage", "Damage of world bosses", ""),
    ("Rate.Creature.Aggro", "Aggro distance", "Multiplier of the aggro radius. 0 = creatures never attack on their own."),
    ("Death.SicknessLevel", "Level from which resurrection sickness applies", "11 = official. 71 = never."),
    ("Death.CorpseReclaimDelay.PvE", "Increasing corpse reclaim delay (PvE)", ""),
    ("Instance.IgnoreLevel", "Ignore the level required by instances", ""),
    ("Instance.IgnoreRaid", "Enter raids without a raid group", "Handy when playing solo with a few companions."),
    ("Instance.ResetTimeHour", "Instance reset hour", "Daily reset of heroics and weekly reset of raids."),
    ("Rate.InstanceResetTime", "Reset delay multiplier", ""),
    ("Quests.IgnoreRaid", "Group quests can be done in a raid", ""),
    ("Arena.AutoDistributePoints", "Automatic distribution of arena points", ""),
    ("Arena.AutoDistributeInterval", "Distribution interval (days)", ""),
    ("MaxHonorPoints", "Maximum honor points", ""),
    ("MaxArenaPoints", "Maximum arena points", ""),
    ("StartHonorPoints", "Starting honor points", ""),
    ("StartArenaPoints", "Starting arena points", ""),
    ("Battleground.CastDeserter", "Deserter penalty when leaving a battleground", ""),
    ("Battleground.QueueAnnouncer.Join", "Announce battleground queue joins", ""),
    ("AllowTwoSide.Accounts", "Alliance and Horde on the same account", "Handy when playing solo to try both factions."),
    ("AllowTwoSide.Interaction.Chat", "Chat between factions", ""),
    ("AllowTwoSide.Interaction.Channel", "Channels shared by both factions", ""),
    ("AllowTwoSide.Interaction.Group", "Mixed groups", ""),
    ("AllowTwoSide.Interaction.Guild", "Mixed guilds", ""),
    ("AllowTwoSide.Interaction.Auction", "Shared auction house", ""),
    ("AllowTwoSide.Interaction.Mail", "Mail between factions", ""),
    ("AllowTwoSide.WhoList", "/who shared by both factions", ""),
    ("AllowTwoSide.AddFriend", "Friends from the other faction", ""),
    ("HomeCraft.DisableAfkKick", "No disconnection for inactivity", "An away (AFK) character is no longer sent back to the character screen after 15 minutes. A connection that is really lost is still detected and cleaned up. (HomeCraft: on; CMaNGOS: off)"),
    ("HomeCraft.AllowMultipleSessionsPerAccount", "Several characters of one account at the same time (multiboxing)", "Open the game several times and log a different character of the same account into each one. Without this option, a second client logging in disconnects the first. (HomeCraft: on)"),
    ("HomeCraft.MaxSessionsPerAccount", "Simultaneous sessions per account", "Maximum number of clients connected at the same time on one account (1 to 10)."),
    ("GM.LoginState", "GM mode at login", "\"Off\" is advised to play normally: commands stay available, GM mode is turned on with .gm on."),
    ("GM.Visible", "GM visibility at login", ""),
    ("GM.AcceptTickets", "Accept tickets at login", ""),
    ("GM.Chat", "GM badge in the chat", ""),
    ("GM.WhisperingTo", "Accept whispers at login", "A character of a GM account (level 2 or 3) that does not accept whispers does not receive the bots' whispered replies (orders, AI included). \"On\" is advised; in game: .whispers on / off. (HomeCraft: on; CMaNGOS: last saved state, off for a new character)"),
    ("GM.StartLevel", "Level of new GM characters", ""),
    ("Visibility.Distance.Continents", "Outdoor view distance", "In meters (45 to 333). Higher = more load."),
    ("Visibility.Distance.Instances", "View distance in instances", ""),
    ("Visibility.Distance.BGArenas", "View distance in battlegrounds and arenas", ""),
    ("PlayerSave.Interval", "Character save interval (ms)", "900000 = 15 minutes. The launcher's backups force a saveall anyway."),
    ("Instance.UnloadDelay", "Unloading of empty instances (ms)", ""),
    ("Event.Announce", "Announce world events", ""),
];

const GROUPS: &[(&str, &str)] = &[
    ("Bots aléatoires (peuplement du monde)", "Random bots (world population)"),
    ("Champs de bataille et donjons", "Battlegrounds and dungeons"),
    ("Comportement des bots", "Bot behavior"),
    ("Règles du monde", "World rules"),
    ("Progression (taux)", "Progression (rates)"),
    ("Butin", "Loot"),
    ("Difficulté des créatures", "Creature difficulty"),
    ("Instances et donjons héroïques", "Instances and heroic dungeons"),
    ("Arènes et champs de bataille", "Arenas and battlegrounds"),
    ("Factions et social", "Factions and social"),
    ("Sessions", "Sessions"),
    ("Maître de jeu (compte GM)", "Game master (GM account)"),
    ("Technique", "Technical"),
];

const CHOICES: &[(&str, &str)] = &[
    ("Normal (JcE)", "Normal (PvE)"),
    ("JcJ", "PvP"),
    ("Jeu de rôle", "Role-playing"),
    ("Jeu de rôle JcJ", "Role-playing PvP"),
    ("Toujours", "Always"),
    ("Première race seulement", "First character of the race only"),
    ("Jamais", "Never"),
    ("Non", "No"),
    ("Au joueur", "To the player"),
    ("À tous", "To everyone"),
    ("Désactivé", "Off"),
    ("Activé", "On"),
    ("Dernier état enregistré", "Last saved state"),
    ("Invisible", "Invisible"),
    ("Visible", "Visible"),
    ("Oui", "Yes"),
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
