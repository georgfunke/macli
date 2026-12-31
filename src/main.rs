//#![recursion_limit = "256"]
use clap::CommandFactory;
use clap::Parser;
use clap::Subcommand;
use clap::crate_authors;
use clap::crate_name;
use clap::crate_version;
use colored_print::{ceprintln, cformat, cprintln};
//use georg::read_server;
use jiff::{ToSpan, ZonedDateTime};
use matrix2lib::{aktion, aktion_send};
use std::io;
use std::fs;
use std::io::Read;
use std::ops::RangeInclusive;
use std::process::exit;
use serde_derive::Deserialize;
//use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

#[derive(Parser)]
#[command(author, about, long_about = None)]
#[command(
    help_template = "{about-section}\n{author-with-newline} \n{usage-heading}  {usage} \n\n{all-args} {tab}"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    /// Typing Infos ja/nein
    #[arg(long)]
    typing: bool,
    /// Empfänger Raum
    #[arg(long, value_name = "Raum")]
    ziel: Option<String>,
    /// Die zu nutzende toml config Datei
    #[arg(long, value_name = "Config", default_value = "/etc/matrix.toml")]
    config: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Zeitverzögertes Senden verwalten
    Später {
        #[command(subcommand)]
        action: SpäterAction,
    },
    /// Raum aktionen
    Raum {
        #[command(subcommand)]
        action: RaumAction,
    },
    /// Senden Akionen
    Senden {
        #[command(subcommand)]
        action: SendenAction,
    },
    /// Nachrichten Aktionen
    Nachrichten {
        #[command(subcommand)]
        action: NachrichtenAction,
    },
    /// User Aktionen
    User {
        #[command(subcommand)]
        action: UserAction,
    },
    /// Sonstiges
    Sonstiges {
        #[command(subcommand)]
        action: SonstigesAction,
    },
    /// Zeige die Version Infos
    Version,
}

#[derive(Subcommand)]
enum RaumAction {
    #[command(next_help_heading = "Raum Aktionen")]
    /// Erstelle einen Direct Message Raum mit einen User
    ErstelleDm {
        #[arg(long)]
        name: String,
    },
    /// Erstelle einen Gruppen Raum
    ErstelleGruppe {
        #[arg(long)]
        name: String,
    },
    /// Alias-Namen verwalten
    Alias {
        #[command(subcommand)]
        action: AliasAction,
    },
    /// Lade einen User zu deinem Raum ein
    Invite {
        #[arg(long)]
        name: String,
    },
    /// Zeige die eingeladenen Räume
    ZeigeEingeladene,
    /// Dem angegebenen Raum beitreten
    Beitreten {
        #[arg(long)]
        zielraum: String,
    },
    /// Verlasse den angegebenen Raum
    Verlassen {
        #[arg(long)]
        zielraum: String,
    },
    /// Den angegebenen Raum vergessen
    Vergessen {
        #[arg(long)]
        zielraum: String,
    },
    /// Zeige die Infos des angegebenen Raumes
    #[command(visible_aliases = ["zeige-raum-version","zeige-power-level", "zeige-mitglieder", "zeige-alias-namen"])]
    Infos,
    /// Zeige die verlassenen Räume
    ZeigeVerlassene,
    /// Zeige die beigetretenen Räume
    ZeigeBeigetretene,
    /// Zeige die eingeladenen Räume
    ÄndereRaumVersion {
        #[arg(long)]
        version: i8,
    },
    /// Favoriten Status verwalten
    Favorit {
        #[command(subcommand)]
        action: FavoritAction,
    },
    /// Priorität verwalten
    Priorität {
        #[command(subcommand)]
        action: PrioritätAction,
    },
}

#[derive(Subcommand)]
enum AliasAction {
    /// Setze einen Alias Namen
    Erstelle {
        #[arg(long)]
        alias: String,
    },
    /// Entferne diesen Alias Namen
    Lösche {
        #[arg(long)]
        alias: String,
    },
}

#[derive(Subcommand)]
enum UserAction {
    /// Power Level für einen User setzen
    PowerLevelSetzen {
        #[arg(long,value_parser=power_in_range)]
        level: i32,
        username: String,
    },
    /// Verbanne den User aus dem Raum
    Ban {
        #[arg(long, default_value = "Ohne Grund")]
        grund: String,
        username: String,
    },
    /// Hebe die Verbannung des User aus dem Raum auf
    Unban {
        #[arg(long, default_value = "Ohne Grund")]
        grund: String,
        username: String,
    },
    /// Werfe den Nutzer aus dem Raum
    Kick {
        #[arg(long, default_value = "Ohne Grund")]
        grund: String,
        username: String,
    },
    /// Verify mit Emoji
    Verify,
}

#[derive(Subcommand)]
enum SonstigesAction {
    /// Generate shell completion script to stdout and exit
    /// Shell-Completion generieren
    Completion {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

#[derive(Subcommand)]
enum PrioritätAction {
    /// Ändern des Priorität Status des Raumes
    Ändere,
    /// Anzeigen des Priorität Status des Raumes
    Zeige,
}

#[derive(Subcommand)]
enum FavoritAction {
    /// Ändere den Favoriten Status des Raumes
    Ändere,
    /// Anzeigen des Favoriten Status des Raumes
    Zeige,
}

#[derive(Subcommand)]
enum NachrichtenAction {
    /// Eine Nachricht löschen
    Löschen {
        #[arg(long)]
        event_id: String,
    },
    /// Alle Nachrichten älter als <Tage> Tage löschen
    AlteLöschen {
        #[arg(long ,value_parser = redact_in_range)]
        tage: i64,
    },
    /// Eine Nachricht anzeigen
    Anzeigen {
        #[arg(long)]
        event_id: String,
    },
    /// Die letzten <Anzahl> Nachrichten anzeigen
    Letzte {
        #[arg(long)]
        anzahl: u64,
    },
    /// Nachrichten mit dem Text <Text> suchen
    Suchen {
        #[arg(long)]
        text: String,
    },
    /// Anhang der Nachricht <Event_Id> runterladen
    AnhangRunterladen {
        #[arg(long)]
        event_id: String,
        datei: String,
    },
}

#[derive(Subcommand)]
enum SendenAction {
    /// Sende Plain Text mittels Standard Eingabe.
    Stdin {
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "plain")]
        format: String,
    },
    /// Eine Datei senden
    Datei {
        datei: String,
        #[arg(long, default_value = "", default_missing_value = "", num_args = 0..=1)]
        text: Option<String>,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Einen Text senden
    Text {
        #[arg(long)]
        text: String,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Eine Notiz senden
    Notiz {
        #[arg(long)]
        text: String,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Sende eine Antwort auf eine Nachricht
    Reply {
        #[arg(long)]
        event_id: String,
        text: String,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Sende eine Reaction auf eine Nachricht
    React {
        #[arg(long)]
        event_id: String,
        text: String,
    },
    /// Ändere eine Nachricht
    Edit {
        #[arg(long)]
        event_id: String,
        text: String,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
}

#[derive(Subcommand)]
enum SpäterAction {
    /// Nachricht zeitverzögert senden
    SendeText {
        /// Verzögerung in Minuten
        #[arg(long)]
        delay: i64,
        text: String,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Nachricht zeitverzögert senden
    SendeNotiz {
        /// Verzögerung in Minuten
        #[arg(long)]
        delay: i64,
        text: String,
        /// Type (plain, markdown, html)
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Datei zeitverzögert senden
    SendeDatei {
        /// Verzögerung in Minuten
        delay: i64,
        datei: String,
        #[arg(long, default_value = "", default_missing_value = "", num_args = 0..=1)]
        text: Option<String>,
    },
    /// Stoppe das zeitverzögerte Senden der Nachricht
    Abbrechen {
        #[arg(value_name = "DelayID")]
        delay_id: String,
    },
    /// Starte den Timer neu für das zeitverzögerte Senden
    Restart {
        #[arg(value_name = "DelayID")]
        delay_id: String,
    },
    /// Sende die Nachricht sofort
    Jetzt {
        #[arg(value_name = "DelayID")]
        delay_id: String,
    },
    /// Zeige alle wartende Nachrichten
    ZeigeWartende,
}

#[derive(Deserialize)]
pub struct Account {
    server: Matrix,
}

#[derive(Deserialize)]
pub struct Matrix {
    pub user: String,
    pub passwort: String,
    pub raum: String,
    pub host: String,
}

pub fn read_server(filename: String) -> (String, String, String, String) {
    let contents: String = match fs::read_to_string(filename.clone()) {
        Ok(c) => c,
        Err(_) => {
            eprintln!(
                "Could not read
            file `{}`",
                filename
            );
            exit(1);
        }
    };
    let data: Account = match toml::from_str(&contents) {
        Ok(d) => d,
        Err(_) => {
            eprintln!(
                "Unable to load
            data from `{}`",
                filename
            );
            exit(1);
        }
    };
    (
        data.server.user,
        data.server.passwort,
        data.server.raum,
        data.server.host,
    )
}


const REDACT_RANGE: RangeInclusive<i64> = 0..=65535;

fn redact_in_range(s: &str) -> Result<i64, String> {
    let redact: i64 = s.parse().map_err(|_| cformat!("%r:`{s}` isn't a number"))?;
    if REDACT_RANGE.contains(&redact) {
        Ok(redact)
    } else {
        Err(cformat!(
            "%r:redact not in range {}-{}",
            REDACT_RANGE.start(),
            REDACT_RANGE.end()
        ))
    }
}

const POWER_RANGE: RangeInclusive<i32> = 0..=100;

fn power_in_range(s: &str) -> Result<i32, String> {
    let power: i32 = s.parse().map_err(|_| {
        cformat!(
            "%r:'{s}' ist keine Nummer im erlaubten Bereich ({}-{})",
            POWER_RANGE.start(),
            POWER_RANGE.end()
        )
    })?;
    if POWER_RANGE.contains(&power) {
        Ok(power)
    } else {
        Err(cformat!(
            "%r:Level ist nicht im Bereich {}-{}",
            POWER_RANGE.start(),
            POWER_RANGE.end()
        ))
    }
}

#[allow(clippy::unnecessary_unwrap)]
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let cli = Cli::parse();
    let (user, passwort, raum, host) = read_server(cli.config.clone().expect("Fehler").to_string());
    let to = if cli.ziel.is_some() {
        cli.ziel.unwrap()
    } else {
        raum
    };
    match cli.command {
        Commands::Version => {
            let compile_date = compile_time::date_str!();
            let rustc_version = compile_time::rustc_version_str!();
            cprintln!("{} {}", crate_name!(), crate_version!());
            cprintln!("Author: {}", crate_authors!());
            cprintln!("Rust Version: {}", rustc_version);
            cprintln!("Build Date: {}", compile_date);
            exit(0);
        }
        Commands::Sonstiges { action } => match action {
            SonstigesAction::Completion { shell } => {
                clap_complete::generate(
                    shell,
                    &mut Cli::command(),
                    env!("CARGO_BIN_NAME"),
                    &mut io::stdout(),
                );
                exit(0);
            }
        },
        Commands::User { action } => match action {
            UserAction::PowerLevelSetzen { username, level } => {
                let result = aktion()
                    .event_type("power")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .user(username)
                    .level(level)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            UserAction::Kick { username, grund } => {
                let result = aktion()
                    .event_type("kick")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .user(username)
                    .grund(grund)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            UserAction::Ban { username, grund } => {
                let result = aktion()
                    .event_type("ban")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .user(username)
                    .grund(grund)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            UserAction::Unban { username, grund } => {
                let result = aktion()
                    .event_type("unban")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .user(username)
                    .grund(grund)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            UserAction::Verify => {
                let result = aktion()
                    .event_type("verify")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
        },
        Commands::Nachrichten { action } => match action {
            NachrichtenAction::Löschen { event_id } => {
                let result = aktion()
                    .event_type("remove")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .message_id(event_id)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            NachrichtenAction::AlteLöschen { tage } => {
                let result = aktion()
                    .event_type("redact_old_messages")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .max_age_days(tage)
                    .room(to.clone())
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("Es wurden %g:{}%_: Nachrichten gelöscht", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            NachrichtenAction::Anzeigen { event_id } => {
                let result = aktion()
                    .event_type("find")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .message_id(event_id)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            NachrichtenAction::Letzte { anzahl } => {
                let result = aktion()
                    .event_type("fetch")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .typing(false)
                    .fetch_count(anzahl)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Egebnisse:");
                        for message in result {
                            cprintln!("{}\n", message);
                        }
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            NachrichtenAction::Suchen { text } => {
                let result = aktion()
                    .event_type("search")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .nachricht(text)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Suchergebnisse:");
                        for message in result {
                            cprintln!("{}\n", message);
                        }
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            NachrichtenAction::AnhangRunterladen { event_id, datei } => {
                let result = aktion()
                    .event_type("download")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .message_id(event_id)
                    .datei(datei)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        println!("{}", result[0]);
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
        },
        Commands::Später { action } => match action {
            SpäterAction::SendeText { delay, text, format } => {
                let result = aktion()
                    .event_type("text_delayed")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .delay(delay)
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        let later = ZonedDateTime::now().checked_add(delay.minutes());
                        let zeit = later.unwrap().strftime("%Y-%m-%d %H:%M");
                        cprintln!(
                            "%g:Die Nachricht wird um {} zugestellt.\nDelayId: {}",
                            zeit,
                            result[0]
                        );
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SpäterAction::SendeNotiz { delay, text, format } => {
                let result = aktion()
                    .event_type("notiz_delayed")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .delay(delay)
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        let later = ZonedDateTime::now().checked_add(delay.minutes());
                        let zeit = later.unwrap().strftime("%Y-%m-%d %H:%M");
                        cprintln!(
                            "%g:Die Nachricht wird um {} zugestellt.\nDelayId: {}",
                            zeit,
                            result[0]
                        );
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SpäterAction::SendeDatei { delay, datei, text } => {
                let result = aktion()
                    .event_type("datei_delayed")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .nachricht(text.unwrap())
                    .delay(delay)
                    .datei(datei)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        let later = ZonedDateTime::now().checked_add(delay.minutes());
                        let zeit = later.unwrap().strftime("%Y-%m-%d %H:%M");
                        cprintln!(
                            "%g:Die Nachricht wird um {} zugestellt.\nDelayId: {}",
                            zeit,
                            result[0]
                        );
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SpäterAction::Abbrechen { delay_id } => {
                let result = aktion()
                    .event_type("cancel_delay")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .delay_id(delay_id)
                    .call()
                    .await;
                match result {
                    Ok(..) => {
                        cprintln!("Das verzögerte Senden der Nachricht wurde abgebrochen");
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SpäterAction::Restart { delay_id } => {
                let result = aktion()
                    .event_type("restart_delay")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .delay_id(delay_id)
                    .call()
                    .await;
                match result {
                    Ok(..) => {
                        cprintln!(
                            "Der Timer zum verzögertem Senden der Nachricht wurde neu gestartet"
                        );
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SpäterAction::ZeigeWartende  => {
                let result = aktion()
                    .event_type("list_delays")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Noch zu sendende Nachrichten:");
                        for room in result {
                            cprintln!("{}\n", room);
                            }
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SpäterAction::Jetzt { delay_id } => {
                let result = aktion()
                    .event_type("send_now_delay")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .delay_id(delay_id)
                    .call()
                    .await;
                match result {
                    Ok(..) => {
                        cprintln!("Die Nachricht wurde sofort gesendet");
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
        },
        Commands::Senden { action } => match action {
            SendenAction::React { text, event_id } => {
                let result = aktion_send()
                    .event_type("react")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .message_id(event_id)
                    .nachricht(text)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Reaktion gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SendenAction::Reply { text, event_id, format } => {
                let result = aktion_send()
                    .event_type("reply")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .message_id(event_id)
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Nachricht gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SendenAction::Edit { text, event_id, format } => {
                let result = aktion_send()
                    .event_type("edit")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .message_id(event_id)
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Nachricht gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SendenAction::Text { text, format } => {
                let result = aktion_send()
                    .event_type("text")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Nachricht gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SendenAction::Notiz { text, format } => {
                let result = aktion_send()
                    .event_type("notiz")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Nachricht gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SendenAction::Stdin {format } => {
                let mut text = String::new();
                let _ = io::stdin().read_to_string(&mut text);
                let result = aktion_send()
                    .event_type("text")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .nachricht(text)
                    .text_type(format)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Nachricht gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            SendenAction::Datei { datei, text, format } => {
                let result = aktion_send()
                    .event_type("datei")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .nachricht(text.unwrap())
                    .text_type(format)
                    .datei(datei)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Nachricht gesendet\nEventId:%_:\n{}", result.unwrap());
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
        },

        Commands::Raum { action } => match action {
            RaumAction::Priorität { action } => match action {
                PrioritätAction::Zeige => {
                    let result = aktion()
                        .event_type("get_priority")
                        .homeserver(host)
                        .username(user)
                        .password(passwort)
                        .room(to.clone())
                        .typing(false)
                        .call()
                        .await;
                    match result {
                        Ok(result) => {
                            if result[0] == "false" {
                                cprintln!("Priorität: %g:Hoch");
                            } else {
                                cprintln!("Priorität: %r:Niedrig");
                            }
                            exit(0)
                        }
                        Err(result) => {
                            ceprintln!("%r:Fehler:\n{}", result);
                            exit(1);
                        }
                    }
                }
                PrioritätAction::Ändere => {
                    let result = aktion()
                        .event_type("priority")
                        .homeserver(host)
                        .username(user)
                        .password(passwort)
                        .room(to.clone())
                        .typing(false)
                        .call()
                        .await;
                    match result {
                        Ok(result) => {
                            if result[0] == "false" {
                                cprintln!("Priorität: %g:Hoch");
                            } else {
                                cprintln!("Priorität: %r:Niedrig");
                            }
                            exit(0)
                        }
                        Err(result) => {
                            ceprintln!("%r:Fehler:\n{}", result);
                            exit(1);
                        }
                    }
                }
            },
            RaumAction::Favorit { action } => match action {
                FavoritAction::Ändere => {
                    let result = aktion()
                        .event_type("favorit")
                        .homeserver(host)
                        .username(user)
                        .password(passwort)
                        .room(to.clone())
                        .typing(false)
                        .call()
                        .await;
                    match result {
                        Ok(result) => {
                            if result[0] == "true" {
                                cprintln!("Favorit: %g:Ja");
                            } else {
                                cprintln!("Favorit: %r:Nein");
                            }
                            exit(0)
                        }
                        Err(result) => {
                            ceprintln!("%r:Fehler:\n{}", result);
                            exit(1);
                        }
                    }
                }
                FavoritAction::Zeige => {
                    let result = aktion()
                        .event_type("get_favorit")
                        .homeserver(host)
                        .username(user)
                        .password(passwort)
                        .room(to.clone())
                        .typing(false)
                        .call()
                        .await;
                    match result {
                        Ok(result) => {
                            if result[0] == "true" {
                                cprintln!("Favorit: %g:Ja");
                            } else {
                                cprintln!("Favorit: %r:Nein");
                            }
                            exit(0)
                        }
                        Err(result) => {
                            ceprintln!("%r:Fehler:\n{}", result);
                            exit(1);
                        }
                    }
                }
            },

            RaumAction::Alias { action } => match action {
                AliasAction::Erstelle { alias } => {
                    let result = aktion()
                        .event_type("set_alias")
                        .homeserver(host)
                        .username(user)
                        .password(passwort)
                        .room(to.clone())
                        .set_alias(alias)
                        .typing(false)
                        .call()
                        .await;
                    match result {
                        Ok(result) => {
                            cprintln!("%g: Setze Alias:");
                            for room in result {
                                cprintln!("{}", room);
                            }
                            exit(0);
                        }
                        Err(result) => {
                            ceprintln!("%r:Fehler:\n{}", result);
                            exit(1);
                        }
                    }
                }
                AliasAction::Lösche { alias } => {
                    let result = aktion()
                        .event_type("remove_alias")
                        .homeserver(host)
                        .username(user)
                        .password(passwort)
                        .room(to.clone())
                        .remove_alias(alias)
                        .typing(false)
                        .call()
                        .await;
                    match result {
                        Ok(..) => exit(0),
                        Err(result) => {
                            ceprintln!("%r:Fehler:\n{}", result);
                            exit(1);
                        }
                    }
                }
            },
            RaumAction::ErstelleGruppe { name } => {
                let result = aktion()
                    .event_type("create_chat")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .user(name)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:RoomId:");
                        for room in result {
                            cprintln!("{:?}\n", room);
                        }
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::ErstelleDm { name } => {
                let result = aktion()
                    .event_type("create_dm")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .user(name)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:RoomId:%_:\n{}", result[0]);
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::Invite { name } => {
                let result = aktion()
                    .event_type("invite")
                    .homeserver(host)
                    .username(name)
                    .password(passwort)
                    .room(to.clone())
                    .user(user)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::Vergessen { zielraum } => {
                let result = aktion()
                    .event_type("forget")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .raum(zielraum)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::Verlassen { zielraum } => {
                let result = aktion()
                    .event_type("leave")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .raum(zielraum)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::Beitreten { zielraum } => {
                let result = aktion()
                    .event_type("join")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .raum(zielraum)
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("{}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::Infos => {
                let result = aktion()
                    .event_type("get_room_infos")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Room infos:");
                        for room in result {
                            cprintln!("{}", room);
                        }
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::ZeigeVerlassene => {
                let result = aktion()
                    .event_type("left")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Left Rooms:");
                        for room in result {
                            cprintln!("{}\n", room);
                        }
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::ZeigeBeigetretene => {
                let result = aktion()
                    .event_type("joined")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g:Joined Rooms:");
                        for room in result {
                            cprintln!("{:?}\n", room);
                        }
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::ÄndereRaumVersion { version } => {
                let result = aktion()
                    .event_type("room_version")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room_version(version)
                    .room(to.clone())
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(result) => {
                        cprintln!("%g: Die neue Raum Id ist: {}", result[0]);
                        exit(0);
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
            RaumAction::ZeigeEingeladene => {
                let result = aktion()
                    .event_type("invited")
                    .homeserver(host)
                    .username(user)
                    .password(passwort)
                    .room(to.clone())
                    .typing(false)
                    .call()
                    .await;
                match result {
                    Ok(_result) => {
                        //cprintln!("{}", result[0]);
                        exit(0)
                    }
                    Err(result) => {
                        ceprintln!("%r:Fehler:\n{}", result);
                        exit(1);
                    }
                }
            }
        },
    }
}
