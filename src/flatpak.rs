//! O `flatpak` do usuário: os comandos (instalar, remover, atualizar, listar,
//! abrir), a leitura de `flatpak list` e o progresso tirado da saída.

use crate::command::CommandLine;
use crate::flathub::is_valid_app_id;
use crate::model::InstalledApp;

pub const REMOTE: &str = "flathub";
pub const REMOTE_URL: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

/// Garante o remoto `flathub` do usuário (não faz nada se ele já existe).
pub fn build_remote_add() -> CommandLine {
    CommandLine::new("flatpak", &["remote-add", "--user", "--if-not-exists", REMOTE, REMOTE_URL])
}

pub fn build_install(id: &str) -> CommandLine {
    CommandLine::new("flatpak", &["install", "--user", "-y", "--noninteractive", REMOTE]).with_arg(id)
}

pub fn build_uninstall(id: &str) -> CommandLine {
    CommandLine::new("flatpak", &["uninstall", "--user", "-y", "--noninteractive"]).with_arg(id)
}

pub fn build_update_all() -> CommandLine {
    CommandLine::new("flatpak", &["update", "--user", "-y", "--noninteractive"])
}

pub fn build_list() -> CommandLine {
    CommandLine::new("flatpak", &["list", "--user", "--app", "--columns=application,name,version"])
}

/// Apps do usuário com atualização no remoto.
pub fn build_updates() -> CommandLine {
    CommandLine::new("flatpak", &["remote-ls", "--user", "--updates", "--app", "--columns=application"])
}

pub fn build_run(id: &str) -> CommandLine {
    CommandLine::new("flatpak", &["run"]).with_arg(id)
}

/// Uma linha `id<TAB>nome<TAB>versão`; sem nome, vale o id.
fn parse_list_line(line: &str) -> Option<InstalledApp> {
    let mut columns = line.split('\t').map(str::trim);
    let id = columns.next().filter(|id| is_valid_app_id(id))?.to_string();
    let name = columns.next().filter(|n| !n.is_empty()).unwrap_or(&id).to_string();
    let version = columns.next().unwrap_or_default().to_string();
    Some(InstalledApp { id, name, version })
}

pub fn parse_list(output: &str) -> Vec<InstalledApp> {
    output.lines().filter_map(parse_list_line).collect()
}

pub fn parse_ids(output: &str) -> Vec<String> {
    output.lines().map(str::trim).filter(|id| is_valid_app_id(id)).map(str::to_string).collect()
}

/// Lê a saída do `flatpak` aos pedaços e calcula o progresso geral (0 a 1).
///
/// O `flatpak` sem terminal escreve "Installing 1/2… ███ 45%" e redesenha a
/// linha com `\r`; o verbo muda com o idioma, então só contam o contador de
/// passos ("1/2…") e a porcentagem.
#[derive(Debug, Default)]
pub struct ProgressReader {
    pending: Vec<u8>,
    step: u32,
    steps: u32,
    last: Option<f64>,
}

impl ProgressReader {
    /// Devolve o progresso geral quando ele mudou com este pedaço.
    pub fn feed(&mut self, chunk: &[u8]) -> Option<f64> {
        self.pending.extend_from_slice(chunk);
        let mut changed = None;
        while let Some(end) = self.pending.iter().position(|b| *b == b'\r' || *b == b'\n') {
            let segment: Vec<u8> = self.pending.drain(..=end).collect();
            changed = self.read_segment(&String::from_utf8_lossy(&segment)).or(changed);
        }
        changed
    }

    fn read_segment(&mut self, segment: &str) -> Option<f64> {
        if let Some((step, steps)) = segment.split_whitespace().find_map(parse_step) {
            self.step = step;
            self.steps = steps;
        }
        let percent = segment.split_whitespace().find_map(parse_percent)?;
        let overall = self.compute(percent);
        if self.last == Some(overall) {
            return None;
        }
        self.last = Some(overall);
        Some(overall)
    }

    /// Passos já feitos mais a fração do atual; sem contador, um passo só.
    fn compute(&mut self, percent: u32) -> f64 {
        if self.steps == 0 {
            (self.step, self.steps) = (1, 1);
        }
        let done = (self.step - 1) * 100 + percent;
        (f64::from(done) / f64::from(self.steps * 100)).clamp(0.0, 1.0)
    }
}

/// "1/2…" ou "1/2..." (sem as reticências não é contador de passos).
fn parse_step(token: &str) -> Option<(u32, u32)> {
    let counter = token.strip_suffix('…').or_else(|| token.strip_suffix("..."))?;
    let (step, steps) = counter.split_once('/')?;
    let (step, steps): (u32, u32) = (step.parse().ok()?, steps.parse().ok()?);
    (step >= 1 && step <= steps).then_some((step, steps))
}

fn parse_percent(token: &str) -> Option<u32> {
    token.strip_suffix('%')?.parse().ok().filter(|p| *p <= 100)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::FLATPAK_LIST;

    fn line(c: CommandLine) -> String {
        c.to_line()
    }

    #[test]
    fn commands_are_per_user_and_non_interactive() {
        assert_eq!(
            line(build_remote_add()),
            "flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo"
        );
        assert_eq!(
            line(build_install("org.gnome.Calculator")),
            "flatpak install --user -y --noninteractive flathub org.gnome.Calculator"
        );
        assert_eq!(
            line(build_uninstall("org.gnome.Calculator")),
            "flatpak uninstall --user -y --noninteractive org.gnome.Calculator"
        );
        assert_eq!(line(build_update_all()), "flatpak update --user -y --noninteractive");
        assert_eq!(line(build_list()), "flatpak list --user --app --columns=application,name,version");
        assert_eq!(line(build_updates()), "flatpak remote-ls --user --updates --app --columns=application");
        assert_eq!(line(build_run("org.gnome.Calculator")), "flatpak run org.gnome.Calculator");
    }

    #[test]
    fn ids_are_a_single_argument() {
        let c = build_install("org.example.App");
        assert_eq!(c.args.last().map(String::as_str), Some("org.example.App"));
    }

    #[test]
    fn list_output_becomes_installed_apps() {
        let apps = parse_list(FLATPAK_LIST);
        assert_eq!(
            apps,
            vec![
                InstalledApp {
                    id: "io.github.mateusseiboth.CapivaRDP".into(),
                    name: "CapivaRDP".into(),
                    version: "0.1.0".into()
                },
                InstalledApp { id: "org.gnome.Calculator".into(), name: "Calculadora".into(), version: "51.1".into() },
                InstalledApp { id: "com.example.NoVersion".into(), name: "Sem versão".into(), version: "".into() },
            ]
        );
    }

    #[test]
    fn list_lines_without_name_use_the_id() {
        assert_eq!(parse_list("org.example.Bare\n")[0].name, "org.example.Bare");
        assert!(parse_list("").is_empty());
    }

    #[test]
    fn update_ids_one_per_line() {
        assert_eq!(parse_ids("org.a.One\n\n  org.b.Two  \n"), vec!["org.a.One", "org.b.Two"]);
    }

    fn feed_all(reader: &mut ProgressReader, text: &str) -> Vec<f64> {
        text.as_bytes().chunks(7).filter_map(|c| reader.feed(c)).collect()
    }

    #[test]
    fn progress_of_a_single_step() {
        let mut r = ProgressReader::default();
        let seen = feed_all(
            &mut r,
            "Looking for matches…\nInstalling 1/1… ██▌  23%  1.2 MB/s  00:12\rInstalling 1/1… ████  50%\r",
        );
        assert_eq!(seen, vec![0.23, 0.5]);
    }

    #[test]
    fn progress_spans_every_step() {
        let mut r = ProgressReader::default();
        let seen = feed_all(&mut r, "Installing 1/2… 50%\rInstalling 1/2… 100%\nInstalling 2/2…  40%\r");
        assert_eq!(seen, vec![0.25, 0.5, 0.7]);
    }

    #[test]
    fn progress_of_updates_and_removals_and_ascii_dots() {
        let mut r = ProgressReader::default();
        assert_eq!(feed_all(&mut r, "Updating 3/4... 50%\n"), vec![0.625]);
        let mut r = ProgressReader::default();
        assert_eq!(feed_all(&mut r, "Uninstalling 1/1… 100%\n"), vec![1.0]);
    }

    #[test]
    fn unrelated_counters_and_repeats_are_ignored() {
        let mut r = ProgressReader::default();
        let seen = feed_all(&mut r, "Pruned 5/10 objects\nInstalling 1/1… 10%\rInstalling 1/1… 10%\r");
        assert_eq!(seen, vec![0.1]);
    }

    #[test]
    fn percent_without_a_step_counts_as_one_step() {
        let mut r = ProgressReader::default();
        assert_eq!(feed_all(&mut r, "Downloading 30%\n"), vec![0.3]);
    }

    #[test]
    fn a_line_split_across_chunks_and_utf8_boundaries() {
        let mut r = ProgressReader::default();
        let bytes = "Instalando 1/1… ████ 75%\r".as_bytes();
        let (a, b) = bytes.split_at(15);
        assert_eq!(r.feed(a), None);
        assert_eq!(r.feed(b), Some(0.75));
    }
}
