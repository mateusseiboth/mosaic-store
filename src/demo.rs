//! Modo demonstração (`MOSAIC_STORE_DEMO=1`): um catálogo inventado, sem rede
//! e sem instalar nada. Serve para capturas de tela e para testar a tela.

use crate::model::{AndroidApp, AndroidList, AppDetail, AppSummary, InstalledApp, Screenshot, Shelf};

/// Um app inventado. O desenho do bloco é um ícone do Mosaic.Controls sobre
/// uma das cores de destaque do telefone.
struct Fake {
    id: &'static str,
    name: &'static str,
    developer: &'static str,
    summary: &'static str,
    about: &'static str,
    category: &'static str,
    glyph: &'static str,
    tint: &'static str,
    rating: f64,
    reviews: u64,
    installs: u64,
    size: u64,
    version: &'static str,
    license: &'static str,
}

const MB: u64 = 1_000_000;

static CATALOG: [Fake; 18] = [
    Fake {
        id: "org.mosaic.demo.Notas",
        name: "Notas Rápidas",
        developer: "Estúdio Caderno",
        summary: "Anote ideias e listas em segundos",
        about: "Escreva notas, listas de compras e lembretes com poucos toques. As notas ficam no aparelho e podem ser fixadas na tela inicial.",
        category: "office",
        glyph: "document_text",
        tint: "#f0a30a",
        rating: 4.6,
        reviews: 12_480,
        installs: 184_000,
        size: 8_400_000,
        version: "3.2.1",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Musica",
        name: "Música Livre",
        developer: "Coletivo Onda",
        summary: "Toque suas músicas e rádios",
        about: "Organize sua coleção por artista, álbum e gênero. Ouça rádios da internet e crie listas para cada momento do dia.",
        category: "audiovideo",
        glyph: "music_note_2",
        tint: "#e51400",
        rating: 4.4,
        reviews: 9_310,
        installs: 152_300,
        size: 21_700_000,
        version: "2.8",
        license: "GPL-2.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Foto",
        name: "Câmera Pro",
        developer: "Lente Aberta",
        summary: "Controle manual de foco e exposição",
        about: "Ajuste foco, ISO e velocidade do obturador. Salve em RAW e veja o histograma ao vivo antes de fotografar.",
        category: "graphics",
        glyph: "camera",
        tint: "#647687",
        rating: 4.2,
        reviews: 4_022,
        installs: 97_800,
        size: 14_200_000,
        version: "1.9.4",
        license: "MIT",
    },
    Fake {
        id: "org.mosaic.demo.Mapas",
        name: "Rotas",
        developer: "Mapa Aberto",
        summary: "Mapas offline e navegação por voz",
        about: "Baixe mapas de cidades inteiras e navegue sem conexão. Rotas a pé, de bicicleta e de carro.",
        category: "utility",
        glyph: "location",
        tint: "#60a917",
        rating: 4.7,
        reviews: 22_905,
        installs: 143_000,
        size: 48_900_000,
        version: "5.0.2",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Correio",
        name: "Correio Simples",
        developer: "Envelope",
        summary: "Todas as suas contas de e-mail",
        about: "Leia e responda mensagens de várias contas num lugar só. Notificações discretas e busca rápida.",
        category: "network",
        glyph: "mail",
        tint: "#0050ef",
        rating: 4.1,
        reviews: 3_118,
        installs: 88_450,
        size: 11_600_000,
        version: "0.42",
        license: "MPL-2.0",
    },
    Fake {
        id: "org.mosaic.demo.Conversa",
        name: "Papo",
        developer: "Fala Comigo",
        summary: "Mensagens com criptografia de ponta a ponta",
        about: "Converse com amigos e grupos. Envie fotos, áudios e arquivos com segurança.",
        category: "network",
        glyph: "chat",
        tint: "#00aba9",
        rating: 4.5,
        reviews: 30_442,
        installs: 201_000,
        size: 36_000_000,
        version: "7.1",
        license: "AGPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Agenda",
        name: "Agenda Clara",
        developer: "Dia a Dia",
        summary: "Compromissos e tarefas juntos",
        about: "Veja o mês, a semana ou o dia. Tarefas com prazo aparecem junto dos compromissos.",
        category: "office",
        glyph: "calendar",
        tint: "#1ba1e2",
        rating: 4.0,
        reviews: 1_870,
        installs: 54_200,
        size: 6_900_000,
        version: "1.4",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Navegador",
        name: "Navegador Leve",
        developer: "Pacote Web",
        summary: "Rápido, privado e feito para o celular",
        about: "Abas ilimitadas, bloqueio de rastreadores e modo leitura. Sincronize favoritos entre aparelhos.",
        category: "network",
        glyph: "globe",
        tint: "#fa6800",
        rating: 4.3,
        reviews: 15_204,
        installs: 176_900,
        size: 92_300_000,
        version: "128.0",
        license: "MPL-2.0",
    },
    Fake {
        id: "org.mosaic.demo.Pintura",
        name: "Ateliê",
        developer: "Pincel Digital",
        summary: "Desenhe e pinte com o dedo",
        about: "Pincéis realistas, camadas e cores ilimitadas. Exporte em PNG ou compartilhe direto.",
        category: "graphics",
        glyph: "paint_brush",
        tint: "#d80073",
        rating: 4.8,
        reviews: 6_733,
        installs: 71_000,
        size: 25_400_000,
        version: "2.0",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Cofre",
        name: "Cofre de Senhas",
        developer: "Chave Mestra",
        summary: "Guarde senhas com segurança",
        about: "Um cofre cifrado para senhas, cartões e notas. Gere senhas fortes e preencha com um toque.",
        category: "utility",
        glyph: "shield",
        tint: "#008a00",
        rating: 4.9,
        reviews: 8_051,
        installs: 66_300,
        size: 9_800_000,
        version: "4.6",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Podcasts",
        name: "Ouvinte",
        developer: "Coletivo Onda",
        summary: "Podcasts com download automático",
        about: "Assine programas, baixe episódios no Wi-Fi e retome de onde parou.",
        category: "audiovideo",
        glyph: "mic",
        tint: "#6a00ff",
        rating: 4.5,
        reviews: 2_954,
        installs: 43_700,
        size: 12_100_000,
        version: "1.12",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Arquivos",
        name: "Pastas",
        developer: "Ordem e Cia",
        summary: "Gerencie arquivos e pastas",
        about: "Copie, mova e compacte arquivos. Acesse pastas de rede e cartões de memória.",
        category: "system",
        glyph: "folder",
        tint: "#825a2c",
        rating: 3.9,
        reviews: 1_205,
        installs: 38_900,
        size: 5_200_000,
        version: "0.9.3",
        license: "GPL-2.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Blocos",
        name: "Blocos Caindo",
        developer: "Fliperama Livre",
        summary: "O clássico de encaixar peças",
        about: "Encaixe as peças, complete linhas e suba de nível. Modo maratona e desafio diário.",
        category: "game",
        glyph: "apps",
        tint: "#aa00ff",
        rating: 4.7,
        reviews: 18_320,
        installs: 163_400,
        size: 18_700_000,
        version: "1.3",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Corrida",
        name: "Corrida Noturna",
        developer: "Pista Quente",
        summary: "Corridas de rua com 40 carros",
        about: "Dispute corridas pela cidade à noite. Personalize carros e enfrente amigos.",
        category: "game",
        glyph: "flash",
        tint: "#e51400",
        rating: 4.3,
        reviews: 7_410,
        installs: 120_100,
        size: 412_000_000,
        version: "2.4",
        license: "LicenseRef-proprietary",
    },
    Fake {
        id: "org.mosaic.demo.Xadrez",
        name: "Xadrez",
        developer: "Tabuleiro",
        summary: "Jogue contra o aparelho ou online",
        about: "Dez níveis de dificuldade, análise de partidas e problemas diários.",
        category: "game",
        glyph: "hand_left",
        tint: "#647687",
        rating: 4.6,
        reviews: 5_280,
        installs: 74_900,
        size: 15_300_000,
        version: "3.0",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Espaco",
        name: "Rumo às Estrelas",
        developer: "Órbita Jogos",
        summary: "Aventura espacial em pixel art",
        about: "Explore planetas, junte recursos e monte sua nave. Mais de 30 horas de aventura.",
        category: "game",
        glyph: "airplane",
        tint: "#0050ef",
        rating: 4.4,
        reviews: 3_607,
        installs: 58_000,
        size: 230_000_000,
        version: "1.0.7",
        license: "MIT",
    },
    Fake {
        id: "org.mosaic.demo.Palavras",
        name: "Caça-Palavras",
        developer: "Letra Certa",
        summary: "Centenas de temas em português",
        about: "Encontre palavras escondidas em temas como frutas, cidades e profissões.",
        category: "game",
        glyph: "keyboard",
        tint: "#60a917",
        rating: 4.1,
        reviews: 2_250,
        installs: 47_300,
        size: 7_700_000,
        version: "2.2",
        license: "GPL-3.0-or-later",
    },
    Fake {
        id: "org.mosaic.demo.Pinball",
        name: "Pinball Neon",
        developer: "Fliperama Livre",
        summary: "Mesas iluminadas e física real",
        about: "Cinco mesas com missões, placar online e modo sem fim.",
        category: "game",
        glyph: "emoji",
        tint: "#f472d0",
        rating: 4.2,
        reviews: 1_980,
        installs: 36_100,
        size: 64_800_000,
        version: "1.5",
        license: "GPL-3.0-or-later",
    },
];

/// "Atualizados recentemente": uma ordem fixa, diferente dos mais baixados.
static RECENT: [&str; 12] = [
    "org.mosaic.demo.Pintura",
    "org.mosaic.demo.Cofre",
    "org.mosaic.demo.Espaco",
    "org.mosaic.demo.Podcasts",
    "org.mosaic.demo.Agenda",
    "org.mosaic.demo.Xadrez",
    "org.mosaic.demo.Arquivos",
    "org.mosaic.demo.Correio",
    "org.mosaic.demo.Palavras",
    "org.mosaic.demo.Foto",
    "org.mosaic.demo.Pinball",
    "org.mosaic.demo.Notas",
];

static INSTALLED: [(&str, &str); 3] =
    [("org.mosaic.demo.Notas", "3.2.0"), ("org.mosaic.demo.Mapas", "5.0.2"), ("org.mosaic.demo.Blocos", "1.3")];
static UPDATES: [&str; 1] = ["org.mosaic.demo.Notas"];

static ANDROID: [(&str, &str); 4] = [
    ("Banco Digital", "br.com.demo.banco"),
    ("Delivery", "br.com.demo.delivery"),
    ("Mensageiro", "com.demo.mensageiro"),
    ("Transporte", "com.demo.transporte"),
];

/// Cores das capturas de tela: a do app e as vizinhas na paleta.
static SHOT_TINTS: [&str; 6] = ["#1ba1e2", "#a4c400", "#f0a30a", "#d80073", "#6a00ff", "#00aba9"];

fn build_summary(fake: &Fake) -> AppSummary {
    AppSummary {
        id: fake.id.into(),
        name: fake.name.into(),
        developer: fake.developer.into(),
        summary: fake.summary.into(),
        icon: String::new(),
        category: fake.category.into(),
        installs: Some(fake.installs),
        rating: Some(fake.rating),
        reviews: Some(fake.reviews),
        glyph: fake.glyph.into(),
        tint: fake.tint.into(),
    }
}

fn find_fake(id: &str) -> Option<&'static Fake> {
    CATALOG.iter().find(|fake| fake.id == id)
}

fn sort_by_installs(mut apps: Vec<AppSummary>) -> Vec<AppSummary> {
    apps.sort_by_key(|app| std::cmp::Reverse(app.installs));
    apps
}

pub fn find_shelf(shelf: Shelf) -> Vec<AppSummary> {
    match shelf {
        Shelf::Popular => sort_by_installs(CATALOG.iter().map(build_summary).collect()),
        Shelf::Recent => RECENT.iter().filter_map(|id| find_fake(id)).map(build_summary).collect(),
        Shelf::Games => sort_by_installs(CATALOG.iter().filter(|f| f.category == "game").map(build_summary).collect()),
    }
}

/// Minúsculas e sem acento, para a busca achar "Música" com "musica".
fn fold(text: &str) -> String {
    text.to_lowercase().chars().map(fold_char).collect()
}

fn fold_char(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        other => other,
    }
}

fn is_match(fake: &Fake, query: &str) -> bool {
    [fake.name, fake.summary, fake.developer].iter().any(|field| fold(field).contains(query))
}

pub fn find_search(query: &str) -> Vec<AppSummary> {
    let query = fold(query.trim());
    if query.is_empty() {
        return Vec::new();
    }
    sort_by_installs(CATALOG.iter().filter(|f| is_match(f, &query)).map(build_summary).collect())
}

fn build_screenshots(fake: &Fake) -> Vec<Screenshot> {
    let tints = std::iter::once(fake.tint).chain(SHOT_TINTS.iter().copied().filter(|t| *t != fake.tint)).take(4);
    tints.map(|tint| Screenshot { url: String::new(), tint: tint.into() }).collect()
}

fn build_description(fake: &Fake) -> String {
    format!(
        "{}\n\n• funciona sem conexão\n• tema claro e escuro\n• feito para a tela do celular\n\n{} é mantido por {}.",
        fake.about, fake.name, fake.developer
    )
}

pub fn find_detail(id: &str) -> Option<AppDetail> {
    let fake = find_fake(id)?;
    Some(AppDetail {
        app: build_summary(fake),
        description: build_description(fake),
        license: fake.license.into(),
        version: fake.version.into(),
        homepage: String::new(),
        screenshots: build_screenshots(fake),
        installed_size: Some(fake.size),
        download_size: Some(fake.size * 2 / 5 + MB),
    })
}

pub fn list_installed() -> Vec<InstalledApp> {
    let build = |(id, version): &(&str, &str)| {
        let name = find_fake(id).map(|f| f.name).unwrap_or(id);
        InstalledApp { id: id.to_string(), name: name.to_string(), version: version.to_string() }
    };
    INSTALLED.iter().map(build).collect()
}

/// Ids que têm atualização na demonstração.
pub fn list_updates() -> Vec<String> {
    UPDATES.iter().map(|id| id.to_string()).collect()
}

pub fn list_android() -> AndroidList {
    let apps =
        ANDROID.iter().map(|(name, package)| AndroidApp { name: name.to_string(), package: package.to_string() });
    AndroidList { apps: apps.collect(), stopped: false }
}

/// APKs "encontrados em Downloads" na demonstração.
pub fn list_apks() -> Vec<std::path::PathBuf> {
    ["F-Droid.apk", "Mensageiro-2.4.apk"]
        .iter()
        .map(|name| std::path::Path::new("/home/demo/Downloads").join(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelves_are_full_and_offline() {
        for shelf in Shelf::ALL {
            let apps = find_shelf(shelf);
            assert!(apps.len() >= 6, "{shelf:?}");
            assert!(apps.iter().all(|a| a.icon.is_empty() && !a.glyph.is_empty() && a.rating.is_some()));
        }
        assert!(find_shelf(Shelf::Games).iter().all(|a| a.category == "game"));
        assert!(find_shelf(Shelf::Popular).iter().any(|a| a.category == "game"));
    }

    #[test]
    fn popular_is_ordered_by_downloads() {
        let installs: Vec<u64> = find_shelf(Shelf::Popular).iter().filter_map(|a| a.installs).collect();
        assert!(installs.windows(2).all(|w| w[0] >= w[1]));
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let names: Vec<String> = find_search("NOTAS").into_iter().map(|a| a.name).collect();
        assert!(names.iter().any(|n| n.contains("Notas")), "{names:?}");
        assert!(!find_search("musica").is_empty(), "acha \"Música\"");
        assert!(find_search("zzzz").is_empty());
        assert!(find_search("  ").is_empty());
    }

    #[test]
    fn every_app_has_a_page() {
        for app in find_shelf(Shelf::Popular).into_iter().chain(find_shelf(Shelf::Games)) {
            let detail = find_detail(&app.id).unwrap();
            assert_eq!(detail.app, app);
            assert!(!detail.description.is_empty() && detail.screenshots.len() >= 3);
            assert!(detail.installed_size.is_some());
            assert!(!detail.description.contains('—'));
        }
        assert_eq!(find_detail("org.nao.Existe"), None);
    }

    #[test]
    fn installed_and_updates_are_part_of_the_catalog() {
        let installed = list_installed();
        assert!(!installed.is_empty());
        assert!(installed.iter().all(|i| find_detail(&i.id).is_some()));
        assert!(list_updates().iter().all(|u| installed.iter().any(|i| &i.id == u)));
        assert!(!list_android().apps.is_empty());
    }
}
