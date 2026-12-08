//! O que a loja pede ao sistema (instalar, remover, atualizar tudo, instalar
//! APK): os comandos de cada pedido e o que a tela diz enquanto roda e se falha.

use std::path::Path;

use crate::command::CommandLine;
use crate::flathub::is_valid_app_id;
use crate::flatpak;
use crate::waydroid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Install(String),
    Uninstall(String),
    UpdateAll,
    InstallApk(String),
}

/// Alvo de "atualizar tudo" na tela (não é um id de app).
pub const ALL: &str = "*";

impl Operation {
    /// Instalar garante antes o remoto `flathub` do usuário.
    pub fn build_commands(&self) -> Vec<CommandLine> {
        match self {
            Operation::Install(id) => vec![flatpak::build_remote_add(), flatpak::build_install(id)],
            Operation::Uninstall(id) => vec![flatpak::build_uninstall(id)],
            Operation::UpdateAll => vec![flatpak::build_update_all()],
            Operation::InstallApk(path) => vec![waydroid::build_install(path)],
        }
    }

    /// O que a tela usa para saber qual botão mostra o progresso.
    pub fn target(&self) -> &str {
        match self {
            Operation::Install(id) | Operation::Uninstall(id) => id,
            Operation::UpdateAll => ALL,
            Operation::InstallApk(path) => path,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Operation::Install(_) => "install",
            Operation::Uninstall(_) => "uninstall",
            Operation::UpdateAll => "update",
            Operation::InstallApk(_) => "apk",
        }
    }

    // Texto de tela: o que houve e o que fazer.
    pub fn failure_notice(&self) -> &'static str {
        match self {
            Operation::Install(_) => "Não foi possível instalar. Verifique a conexão e tente de novo.",
            Operation::Uninstall(_) => "Não foi possível desinstalar. Tente de novo.",
            Operation::UpdateAll => "Não foi possível atualizar. Verifique a conexão e tente de novo.",
            Operation::InstallApk(_) => "Não foi possível instalar o APK. Verifique se o Android está ligado.",
        }
    }

    /// Ids e caminhos vindos de fora só passam se tiverem a forma certa.
    pub fn is_valid(&self) -> bool {
        match self {
            Operation::Install(id) | Operation::Uninstall(id) => is_valid_app_id(id),
            Operation::UpdateAll => true,
            Operation::InstallApk(path) => Path::new(path).is_absolute() && waydroid::is_apk(Path::new(path)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(op: &Operation) -> Vec<String> {
        op.build_commands().iter().map(CommandLine::to_line).collect()
    }

    #[test]
    fn install_adds_the_remote_first() {
        assert_eq!(
            lines(&Operation::Install("org.gnome.Calculator".into())),
            vec![
                "flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo",
                "flatpak install --user -y --noninteractive flathub org.gnome.Calculator",
            ]
        );
    }

    #[test]
    fn the_other_operations_are_one_command() {
        assert_eq!(
            lines(&Operation::Uninstall("org.gnome.Calculator".into())),
            vec!["flatpak uninstall --user -y --noninteractive org.gnome.Calculator"]
        );
        assert_eq!(lines(&Operation::UpdateAll), vec!["flatpak update --user -y --noninteractive"]);
        assert_eq!(lines(&Operation::InstallApk("/tmp/a.apk".into())), vec!["waydroid app install /tmp/a.apk"]);
    }

    #[test]
    fn targets_and_kinds_for_the_screen() {
        assert_eq!(Operation::Install("a.b.C".into()).target(), "a.b.C");
        assert_eq!(Operation::Uninstall("a.b.C".into()).kind(), "uninstall");
        assert_eq!(Operation::UpdateAll.target(), ALL);
        assert_eq!(Operation::UpdateAll.kind(), "update");
        assert_eq!(Operation::InstallApk("/x/y.apk".into()).target(), "/x/y.apk");
        assert_eq!(Operation::InstallApk("/x/y.apk".into()).kind(), "apk");
        assert_eq!(Operation::Install("a.b.C".into()).kind(), "install");
    }

    #[test]
    fn failure_notices_are_short_and_without_dashes() {
        let ops = [
            Operation::Install("a.b.C".into()),
            Operation::Uninstall("a.b.C".into()),
            Operation::UpdateAll,
            Operation::InstallApk("/x/y.apk".into()),
        ];
        for op in ops {
            let notice = op.failure_notice();
            assert!(notice.starts_with("Não foi possível"), "{notice}");
            assert!(!notice.contains('—'));
        }
    }

    #[test]
    fn bad_targets_are_refused() {
        assert!(Operation::Install("org.ok.App".into()).is_valid());
        assert!(!Operation::Install("--system".into()).is_valid());
        assert!(!Operation::Uninstall("x y".into()).is_valid());
        assert!(Operation::UpdateAll.is_valid());
        assert!(Operation::InstallApk("/home/u/a.apk".into()).is_valid());
        assert!(!Operation::InstallApk("/home/u/a.txt".into()).is_valid());
        assert!(!Operation::InstallApk("relativo.apk".into()).is_valid());
    }
}
