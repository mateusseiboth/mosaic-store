//! Quem instala de verdade: o `flatpak` e o `waydroid` do aparelho, ou a
//! demonstração (finge, sem tocar no sistema). Roda na thread de pacotes.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crate::command::CommandLine;
use crate::demo;
use crate::flathub::is_valid_app_id;
use crate::flatpak::{self, ProgressReader};
use crate::model::{AndroidList, InstalledApp};
use crate::operation::Operation;
use crate::waydroid;

pub trait Packages: Send {
    fn list_installed(&mut self) -> Result<Vec<InstalledApp>, String>;
    fn list_updates(&mut self) -> Result<Vec<String>, String>;
    /// Roda o pedido; `progress` recebe de 0 a 1 quando a saída disser.
    fn run(&mut self, operation: &Operation, progress: &mut dyn FnMut(f64)) -> Result<(), String>;
    fn launch(&mut self, id: &str) -> Result<(), String>;
    fn has_android(&self) -> bool;
    fn list_android(&mut self) -> Result<AndroidList, String>;
    fn launch_android(&mut self, package: &str) -> Result<(), String>;
}

/// Fábrica: demonstração (`MOSAIC_STORE_DEMO=1`) ou o sistema.
pub fn build_packages(demo: bool) -> Box<dyn Packages> {
    match demo {
        true => Box::new(DemoPackages::new(Duration::from_millis(150))),
        false => Box::new(SystemPackages::new()),
    }
}

/// Procura um programa nas pastas de `PATH`.
pub fn find_in_path(program: &str, path: &str) -> Option<PathBuf> {
    let dirs = path.split(':').filter(|dir| !dir.is_empty());
    dirs.map(|dir| PathBuf::from(dir).join(program)).find(|candidate| candidate.is_file())
}

fn require_valid(operation: &Operation) -> Result<(), String> {
    match operation.is_valid() {
        true => Ok(()),
        false => Err(format!("pedido recusado: {operation:?}")),
    }
}

// ---- Sistema

pub struct SystemPackages {
    has_waydroid: bool,
}

impl SystemPackages {
    fn new() -> Self {
        let path = std::env::var("PATH").unwrap_or_default();
        Self { has_waydroid: find_in_path("waydroid", &path).is_some() }
    }
}

/// Saída em inglês e previsível ("Installing 1/2…"), independente do idioma do aparelho.
fn build_command(line: &CommandLine) -> Command {
    let mut command = Command::new(&line.program);
    command.args(&line.args).env("LC_ALL", "C.UTF-8").stdin(Stdio::null());
    command
}

/// Roda e devolve a saída; erro com o que o programa disse.
fn run_capture(line: &CommandLine) -> Result<String, String> {
    let output = build_command(line).output().map_err(|e| format!("{}: {e}", line.program))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    match output.status.success() {
        true => Ok(stdout),
        false => Err(format!("{}: {}", line.to_line(), String::from_utf8_lossy(&output.stderr).trim())),
    }
}

/// Lê a saída aos pedaços enquanto roda, passando o progresso adiante.
fn run_with_progress(line: &CommandLine, progress: &mut dyn FnMut(f64)) -> Result<(), String> {
    let mut child = build_command(line)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", line.program))?;
    let errors = collect_stderr(&mut child);
    let mut reader = ProgressReader::default();
    let mut buffer = [0u8; 4096];
    let mut stdout = child.stdout.take().ok_or("sem saída")?;
    while let Ok(read) = stdout.read(&mut buffer) {
        if read == 0 {
            break;
        }
        if let Some(value) = reader.feed(&buffer[..read]) {
            progress(value);
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let errors = errors.join().unwrap_or_default();
    match status.success() {
        true => Ok(()),
        false => Err(format!("{}: {}", line.to_line(), errors.trim())),
    }
}

/// O erro chega por outro cano; lido numa thread para nenhum dos dois encher.
fn collect_stderr(child: &mut Child) -> std::thread::JoinHandle<String> {
    let stderr = child.stderr.take();
    std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut stderr) = stderr {
            let _ = stderr.read_to_string(&mut text);
        }
        text
    })
}

/// Abre sem esperar; uma thread recolhe o processo quando ele terminar.
fn spawn_detached(line: &CommandLine) -> Result<(), String> {
    let mut child = build_command(line)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{}: {e}", line.program))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

impl Packages for SystemPackages {
    fn list_installed(&mut self) -> Result<Vec<InstalledApp>, String> {
        run_capture(&flatpak::build_list()).map(|out| flatpak::parse_list(&out))
    }

    fn list_updates(&mut self) -> Result<Vec<String>, String> {
        run_capture(&flatpak::build_updates()).map(|out| flatpak::parse_ids(&out))
    }

    fn run(&mut self, operation: &Operation, progress: &mut dyn FnMut(f64)) -> Result<(), String> {
        require_valid(operation)?;
        operation.build_commands().iter().try_for_each(|line| run_with_progress(line, progress))
    }

    fn launch(&mut self, id: &str) -> Result<(), String> {
        match is_valid_app_id(id) {
            true => spawn_detached(&flatpak::build_run(id)),
            false => Err(format!("id inválido: {id}")),
        }
    }

    fn has_android(&self) -> bool {
        self.has_waydroid
    }

    /// Com a sessão parada o `waydroid` avisa no registro (stderr) e sai com sucesso.
    fn list_android(&mut self) -> Result<AndroidList, String> {
        let output = build_command(&waydroid::build_list()).output().map_err(|e| e.to_string())?;
        let text = format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        Ok(waydroid::parse_list(&text))
    }

    fn launch_android(&mut self, package: &str) -> Result<(), String> {
        match waydroid::is_valid_package(package) {
            true => spawn_detached(&waydroid::build_launch(package)),
            false => Err(format!("pacote inválido: {package}")),
        }
    }
}

// ---- Demonstração

/// Começa com os instalados do catálogo inventado e finge o progresso em
/// `STEPS` passos.
pub struct DemoPackages {
    installed: Vec<InstalledApp>,
    updates: Vec<String>,
    step_delay: Duration,
}

pub const STEPS: u32 = 20;

impl DemoPackages {
    pub fn new(step_delay: Duration) -> Self {
        Self { installed: demo::list_installed(), updates: demo::list_updates(), step_delay }
    }

    fn pretend_progress(&self, progress: &mut dyn FnMut(f64)) {
        for step in 1..=STEPS {
            std::thread::sleep(self.step_delay);
            progress(f64::from(step) / f64::from(STEPS));
        }
    }

    fn add(&mut self, id: &str) {
        let Some(detail) = demo::find_detail(id) else { return };
        self.installed.retain(|app| app.id != id);
        self.installed.push(InstalledApp { id: id.to_string(), name: detail.app.name, version: detail.version });
    }

    fn remove(&mut self, id: &str) {
        self.installed.retain(|app| app.id != id);
        self.updates.retain(|update| update != id);
    }

    fn apply(&mut self, operation: &Operation) {
        match operation {
            Operation::Install(id) => self.add(id),
            Operation::Uninstall(id) => self.remove(id),
            Operation::UpdateAll => self.updates.clear(),
            Operation::InstallApk(_) => {}
        }
    }
}

impl Packages for DemoPackages {
    fn list_installed(&mut self) -> Result<Vec<InstalledApp>, String> {
        Ok(self.installed.clone())
    }

    fn list_updates(&mut self) -> Result<Vec<String>, String> {
        Ok(self.updates.clone())
    }

    fn run(&mut self, operation: &Operation, progress: &mut dyn FnMut(f64)) -> Result<(), String> {
        require_valid(operation)?;
        self.pretend_progress(progress);
        self.apply(operation);
        Ok(())
    }

    fn launch(&mut self, _id: &str) -> Result<(), String> {
        Ok(())
    }

    fn has_android(&self) -> bool {
        true
    }

    fn list_android(&mut self) -> Result<AndroidList, String> {
        Ok(demo::list_android())
    }

    fn launch_android(&mut self, _package: &str) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn demo() -> DemoPackages {
        DemoPackages::new(Duration::ZERO)
    }

    fn ids(packages: &mut DemoPackages) -> Vec<String> {
        packages.list_installed().unwrap().into_iter().map(|a| a.id).collect()
    }

    #[test]
    fn demo_install_reports_progress_and_adds_the_app() {
        let mut packages = demo();
        let mut seen = Vec::new();
        packages.run(&Operation::Install("org.mosaic.demo.Cofre".into()), &mut |p| seen.push(p)).unwrap();
        assert_eq!(seen.len(), STEPS as usize);
        assert_eq!(seen.last(), Some(&1.0));
        assert!(seen.windows(2).all(|w| w[0] < w[1]));
        assert!(ids(&mut packages).contains(&"org.mosaic.demo.Cofre".to_string()));
        let cofre = packages.list_installed().unwrap().into_iter().find(|a| a.id == "org.mosaic.demo.Cofre").unwrap();
        assert_eq!((cofre.name.as_str(), cofre.version.as_str()), ("Cofre de Senhas", "4.6"));
    }

    #[test]
    fn demo_install_twice_keeps_one() {
        let mut packages = demo();
        let before = ids(&mut packages).len();
        packages.run(&Operation::Install("org.mosaic.demo.Notas".into()), &mut |_| {}).unwrap();
        assert_eq!(ids(&mut packages).len(), before);
    }

    #[test]
    fn demo_uninstall_removes_the_app_and_its_update() {
        let mut packages = demo();
        assert!(packages.list_updates().unwrap().contains(&"org.mosaic.demo.Notas".to_string()));
        packages.run(&Operation::Uninstall("org.mosaic.demo.Notas".into()), &mut |_| {}).unwrap();
        assert!(!ids(&mut packages).contains(&"org.mosaic.demo.Notas".to_string()));
        assert!(packages.list_updates().unwrap().is_empty());
    }

    #[test]
    fn demo_update_all_clears_updates() {
        let mut packages = demo();
        packages.run(&Operation::UpdateAll, &mut |_| {}).unwrap();
        assert!(packages.list_updates().unwrap().is_empty());
    }

    #[test]
    fn demo_refuses_bad_targets_and_has_android() {
        let mut packages = demo();
        assert!(packages.run(&Operation::Install("--system".into()), &mut |_| {}).is_err());
        assert!(packages.has_android());
        assert!(!packages.list_android().unwrap().apps.is_empty());
        assert!(packages.launch("org.mosaic.demo.Notas").is_ok());
        assert!(packages.launch_android("br.com.demo.banco").is_ok());
        assert!(packages.run(&Operation::InstallApk("/tmp/x.apk".into()), &mut |_| {}).is_ok());
    }

    #[test]
    fn programs_are_found_in_path() {
        let dir = std::env::temp_dir().join(format!("mosaic-store-path-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("waydroid"), "#!/bin/sh\n").unwrap();
        let path = format!("/nao/existe:{}", dir.display());
        assert_eq!(find_in_path("waydroid", &path), Some(dir.join("waydroid")));
        assert_eq!(find_in_path("flatpak-nao", &path), None);
        assert_eq!(find_in_path("waydroid", ""), None);
        let _ = fs::remove_dir_all(&dir);
    }
}
