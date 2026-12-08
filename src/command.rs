//! Uma linha de comando a executar: programa e argumentos, sem shell no meio
//! (nada do que vem da rede ou do usuário é interpretado).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLine {
    pub program: String,
    pub args: Vec<String>,
}

impl CommandLine {
    pub fn new(program: &str, args: &[&str]) -> Self {
        Self { program: program.to_string(), args: args.iter().map(|a| a.to_string()).collect() }
    }

    /// Acrescenta um argumento que veio de fora (id, caminho).
    pub fn with_arg(mut self, arg: &str) -> Self {
        self.args.push(arg.to_string());
        self
    }

    /// Para os testes e os registros: `flatpak install --user …`.
    pub fn to_line(&self) -> String {
        std::iter::once(self.program.as_str()).chain(self.args.iter().map(String::as_str)).collect::<Vec<_>>().join(" ")
    }
}
