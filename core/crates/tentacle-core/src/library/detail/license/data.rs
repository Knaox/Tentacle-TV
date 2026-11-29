//! Les licences connues — portage à l'identique de `packages/shared/src/data/media-licenses.ts` :
//! les licences Creative Commons qu'une étiquette de Jellyfin peut nommer, et les films ouverts
//! connus (Blender Studio), reconnus par leur titre et leur année.

/// Une licence : son identifiant, son nom entier, son texte, son badge.
pub(super) struct License {
    pub kind: &'static str,
    pub full_name: &'static str,
    pub url: &'static str,
    pub badge: &'static str,
}

const fn cc(kind: &'static str, full_name: &'static str, path: &'static str, badge: &'static str) -> License {
    License {
        kind,
        full_name,
        url: path,
        badge,
    }
}

/// `CC_LICENSE_MAP`, dans son ordre (la première qui convient l'emporte).
pub(super) const CC_LICENSES: [License; 7] = [
    cc(
        "CC-BY-4.0",
        "Creative Commons Attribution 4.0 International",
        "https://creativecommons.org/licenses/by/4.0/",
        "https://licensebuttons.net/l/by/4.0/88x31.png",
    ),
    cc(
        "CC-BY-SA-4.0",
        "Creative Commons Attribution-ShareAlike 4.0 International",
        "https://creativecommons.org/licenses/by-sa/4.0/",
        "https://licensebuttons.net/l/by-sa/4.0/88x31.png",
    ),
    cc(
        "CC-BY-NC-4.0",
        "Creative Commons Attribution-NonCommercial 4.0 International",
        "https://creativecommons.org/licenses/by-nc/4.0/",
        "https://licensebuttons.net/l/by-nc/4.0/88x31.png",
    ),
    cc(
        "CC-BY-NC-SA-4.0",
        "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International",
        "https://creativecommons.org/licenses/by-nc-sa/4.0/",
        "https://licensebuttons.net/l/by-nc-sa/4.0/88x31.png",
    ),
    cc(
        "CC-BY-ND-4.0",
        "Creative Commons Attribution-NoDerivatives 4.0 International",
        "https://creativecommons.org/licenses/by-nd/4.0/",
        "https://licensebuttons.net/l/by-nd/4.0/88x31.png",
    ),
    cc(
        "CC-BY-NC-ND-4.0",
        "Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International",
        "https://creativecommons.org/licenses/by-nc-nd/4.0/",
        "https://licensebuttons.net/l/by-nc-nd/4.0/88x31.png",
    ),
    cc(
        "CC0-1.0",
        "CC0 1.0 Universal (Public Domain Dedication)",
        "https://creativecommons.org/publicdomain/zero/1.0/",
        "https://licensebuttons.net/p/zero/1.0/88x31.png",
    ),
];

/// Un film ouvert connu (`KNOWN_OPEN_SOURCE_MEDIA`) : tous sous CC-BY-4.0.
pub(super) struct Known {
    pub title: &'static str,
    pub year: i64,
    pub notice: &'static str,
    pub creators: &'static [(&'static str, &'static str)],
    pub source_url: &'static str,
    pub source_name: &'static str,
}

const FOUNDATION: &str = "Blender Foundation";

pub(super) const KNOWN: [Known; 7] = [
    Known {
        title: "Spring",
        year: 2019,
        notice: "\u{a9} Blender Foundation | studio.blender.org",
        creators: &[
            ("Andreas Goralczyk", "Director"),
            ("Francesco Siddi", "Producer"),
            ("Ton Roosendaal", "Executive Producer"),
            ("David Revoy", "Concept Art"),
        ],
        source_url: "https://studio.blender.org/projects/spring/",
        source_name: "Blender Studio",
    },
    Known {
        title: "Big Buck Bunny",
        year: 2008,
        notice: "\u{a9} Blender Foundation | www.bigbuckbunny.org",
        creators: &[("Sacha Goedegebure", "Director")],
        source_url: "https://www.bigbuckbunny.org/",
        source_name: FOUNDATION,
    },
    Known {
        title: "Sintel",
        year: 2010,
        notice: "\u{a9} Blender Foundation | durian.blender.org",
        creators: &[("Colin Levy", "Director")],
        source_url: "https://durian.blender.org/",
        source_name: FOUNDATION,
    },
    Known {
        title: "Elephants Dream",
        year: 2006,
        notice: "\u{a9} Blender Foundation | orange.blender.org",
        creators: &[("Bassam Kurdali", "Director")],
        source_url: "https://orange.blender.org/",
        source_name: FOUNDATION,
    },
    Known {
        title: "Tears of Steel",
        year: 2012,
        notice: "\u{a9} Blender Foundation | mango.blender.org",
        creators: &[("Ian Hubert", "Director")],
        source_url: "https://mango.blender.org/",
        source_name: FOUNDATION,
    },
    Known {
        title: "Cosmos Laundromat",
        year: 2015,
        notice: "\u{a9} Blender Foundation | gooseberry.blender.org",
        creators: &[("Mathieu Auvray", "Director")],
        source_url: "https://gooseberry.blender.org/",
        source_name: FOUNDATION,
    },
    Known {
        title: "Agent 327: Operation Barbershop",
        year: 2017,
        notice: "\u{a9} Blender Foundation | agent327.com",
        creators: &[("Hjalti Hjalmarsson", "Director"), ("Colin Levy", "Director")],
        source_url: "https://agent327.com/",
        source_name: FOUNDATION,
    },
];
