//! Los dibujos de Claudito, punto a punto: «.» es transparente y cada letra, un color de su paleta. Cada fila es una fila de puntos.

pub struct Sprite { pub paleta: &'static [(u8, u32)], pub manga: Option<u32>, pub filas: &'static [&'static str] }

/// Los de trabajo, los de estación y los de las fechas especiales.
pub fn gorro(n: &str) -> Option<&'static Sprite> {
    Some(match n {
        "hardhat" => &Sprite { paleta: &[(b'y', 0xF5C518), (b'Y', 0xFFE680), (b'h', 0xD9A70F), (b'b', 0xE0A800), (b'k', 0x9C7800)], manga: None, filas: &[
            "..........kkkkkk..........",
            "........kyYYyhyyyk........",
            ".......kyYYyyhyyyyk.......",
            "......kyyyyyyhyyyyyk......",
            "......kyyyyyyhyyyyyk......",
            "......kyyyyyyhyyyyyk......",
            "..kbbbbbbbbbbbbbbbbbbbbk..",
            ".kbbbbbbbbbbbbbbbbbbbbbbk.",
        ] },
        "miner" => &Sprite { paleta: &[(b'o', 0xE8590C), (b'O', 0xFD7E14), (b'g', 0x495057), (b'w', 0xFFF3BF), (b'W', 0xFFFFFF), (b'k', 0x8A3306)], manga: None, filas: &[
            "..........kkkkkk..........",
            "........koooooooook.......",
            ".......koooggggoooook.....",
            "......kooooggwwgoooook....",
            "......koooogwWwgoooook....",
            "......kooooggggggooook....",
            "..kOOOOOOOOOOOOOOOOOOOOk..",
            ".kOOOOOOOOOOOOOOOOOOOOOOk.",
        ] },
        "detective" => &Sprite { paleta: &[(b'c', 0x8B5E3C), (b'C', 0x6B4226), (b'D', 0x4A2C17)], manga: None, filas: &[
            "..........DD..DD..........",
            "............DD............",
            "........DcCcCcCcCD........",
            ".......DCcCcCcCcCcD.......",
            "......DcCcCcCcCcCcCD......",
            "......DCcCcCcCcCcCcD......",
            "......DcCcCcCcCcCcCD......",
            ".DDDDDDDDDDDDDDDDDDDDDDDD.",
        ] },
        "explorer" => &Sprite { paleta: &[(b'e', 0xE9D8A6), (b'E', 0xFFF8E1), (b'g', 0x6B8E23), (b's', 0xC9B37E), (b'k', 0x8A7440)], manga: None, filas: &[
            "............kk............",
            ".........keeeeeek.........",
            "........keEEeeeeek........",
            ".......keEeeeeeeeek.......",
            "......keeeeeeeeeeeek......",
            "......kggggggggggggk......",
            ".kssssssssssssssssssssssk.",
            "..kkkkkkkkkkkkkkkkkkkkkk..",
        ] },
        "captain" => &Sprite { paleta: &[(b'w', 0xF8F9FA), (b'k', 0x868E96), (b'y', 0xFAB005), (b'A', 0x1C2A4A), (b'n', 0x1C2A4A), (b'K', 0x111111)], manga: None, filas: &[
            "......kkkkkkkkkkkkkk......",
            "....kwwwwwwwwwwwwwwwwk....",
            "...kwwwwwwwwyyyywwwwwwk...",
            "...kwwwwwwwwyAAywwwwwwk...",
            "....kwwwwwwwyyyywwwwwk....",
            "......nnnnnnnnnnnnnn......",
            "......nyyyyyyyyyyyyn......",
            ".......KKKKKKKKKKKKKK.....",
        ] },
        "wizard" => &Sprite { paleta: &[(b'p', 0x5F3DC4), (b'P', 0x7048E8), (b'y', 0xFFD43B), (b'k', 0x3B2381)], manga: None, filas: &[
            "...............kk.........",
            "..............kpk.........",
            ".............kppk.........",
            "............kpppk.........",
            "...........kpppppk........",
            "...........kppyppk........",
            "..........kppyyyppk.......",
            "..........kpppyppppk......",
            ".........kpppppppppk......",
            ".........kyyyyyyyyyyk.....",
            "........kppppppppppppk....",
            ".kPPPPPPPPPPPPPPPPPPPPPPk.",
            "..kkkkkkkkkkkkkkkkkkkkkk..",
        ] },
        "beret" => &Sprite { paleta: &[(b'r', 0xC92A2A), (b'R', 0xFF8787), (b'd', 0x7D1515)], manga: None, filas: &[
            "...............d..........",
            "...............d..........",
            "........drrrrrrrrrrd......",
            ".....drrRRrrrrrrrrrrrd....",
            "....drrRRrrrrrrrrrrrrrrd..",
            "....drrrrrrrrrrrrrrrrrrd..",
            ".....dddddddddddddddddd...",
        ] },
        "beanie" => &Sprite { paleta: &[(b'b', 0x228BE6), (b'r', 0xFA5252), (b'y', 0xFCC419), (b'g', 0x40C057), (b'B', 0x1864AB), (b's', 0x495057)], manga: None, filas: &[
            ".............s............",
            "..........bbbrrryy........",
            "........bbbbbrrryyyy......",
            ".......bbbbbbrrryyyyg.....",
            "......bbbbbbbrrryyyggg....",
            "......bbbbbbbrrryyyggg....",
            "....BBBBBBBBBBBBBBBBBBBB..",
        ] },
        "nightcap" => &Sprite { paleta: &[(b'n', 0x4263EB), (b'y', 0xFFE066), (b'w', 0xF1F3F5), (b'g', 0xADB5BD)], manga: None, filas: &[
            "..........nnnnnnnnn.......",
            "........nnnnnnnnnnnnnn....",
            ".......nnnynnnnnnnnnnnnn..",
            "......nnnnnnnnnnynnnn.nnn.",
            "......nnnnnnnnnnnnnnn..nww",
            ".....wwwwwwwwwwwwwwwwww.ww",
            ".....gggggggggggggggggg...",
        ] },
        "party" => &Sprite { paleta: &[(b'p', 0xF06595), (b'y', 0xFFD43B), (b'b', 0x74C0FC), (b'k', 0xA61E4D)], manga: None, filas: &[
            ".............bb...........",
            "............bbbb..........",
            ".............kk...........",
            "............kpyk..........",
            "............kppk..........",
            "...........kpppbk.........",
            "...........kyppppk........",
            "..........kppppypk........",
            "..........kpbpppppk.......",
            ".........kpppppyppk.......",
            ".........yyyyyyyyyyy......",
        ] },
        "spring" => &Sprite { paleta: &[(b'p', 0xF783AC), (b'w', 0xFFFFFF), (b'v', 0xB197FC), (b'y', 0xFFD43B), (b'g', 0x2F9E44), (b'L', 0x69DB7C)], manga: None, filas: &[
            "....pp......ww......vv....",
            "...pyyp....wyyw....vyyv...",
            ".ggpyypgLggwyywggLgvyyvgg.",
            "..gLppgggLggwwggLgggvvLg..",
        ] },
        "summer" => &Sprite { paleta: &[(b's', 0xF2D388), (b'S', 0xE0B84C), (b'k', 0xB58B2A), (b'r', 0xE03131)], manga: None, filas: &[
            ".........kkkkkkkk.........",
            "........kSsSsSsSsk........",
            ".......ksSsSsSsSsSk.......",
            "......kSsSsSsSsSsSsk......",
            "......krrrrrrrrrrrrk......",
            "..kSsSsSsSsSsSsSsSsSsSsk..",
            ".kssssssssssssssssssssssk.",
        ] },
        "autumn" => &Sprite { paleta: &[(b'c', 0xC68642), (b'C', 0xA5662B), (b'd', 0x6B3F16), (b's', 0x4A2C17), (b'o', 0xF76707), (b'O', 0xD9480F)], manga: None, filas: &[
            "............sss...o.......",
            "............ss...ooo......",
            "........dcCcCcCcCoOo......",
            "......dcCcCcCcCcCcOd......",
            ".....dCcCcCcCcCcCcCcd.....",
            "....dcCcCcCcCcCcCcCcCd....",
            "...dCcCcCcCcCcCcCcCcCcd...",
            "...dddddddddddddddddddd...",
        ] },
        "winter" => &Sprite { paleta: &[(b'w', 0xF8F9FA), (b'g', 0xCED4DA), (b't', 0x1C7ED6), (b'T', 0x1864AB)], manga: None, filas: &[
            "...........wwww...........",
            "..........wwwwgg..........",
            "...........wwgg...........",
            ".........tttttttt.........",
            ".......tttTtttTtttT.......",
            "......tttTtttTtttTtt......",
            "......ttTtttTtttTttt......",
            "...wgwgwgwgwgwgwgwgwgwg...",
            "...wgwgwgwgwgwgwgwgwgwg...",
        ] },
        "christmas" => &Sprite { paleta: &[(b'r', 0xE03131), (b'R', 0xC92A2A), (b'w', 0xF8F9FA), (b'g', 0xDEE2E6)], manga: None, filas: &[
            "......................ww..",
            "....................wwww..",
            ".................rrrrww...",
            "..............rrrrrrr.....",
            "...........rrrrrrrrrr.....",
            "........rrrrrrRrrrrrr.....",
            "......rrrrrrrrrrrRrrrr....",
            "...wwwwwwwwwwwwwwwwwwwww..",
            "...wgwwwgwwwwgwwwwgwwwgw..",
        ] },
        "halloween" => &Sprite { paleta: &[(b'k', 0x212529), (b'K', 0x495057), (b'o', 0xF76707)], manga: None, filas: &[
            "...............kk.........",
            ".............kkk..........",
            "............kkkk..........",
            "...........kkKkk..........",
            "..........kkkkkkk.........",
            ".........kkkkKkkkk........",
            "........kooooooooook......",
            ".kkkkkkkkkkkkkkkkkkkkkkkk.",
            "..KKKKKKKKKKKKKKKKKKKKKK..",
        ] },
        "muertos" => &Sprite { paleta: &[(b'o', 0xF76707), (b'O', 0xE8590C), (b'y', 0xFCC419), (b'g', 0x2F9E44), (b'L', 0x69DB7C), (b'p', 0xE64980)], manga: None, filas: &[
            "...oo.....yy.....pp...oo..",
            "..oyyo...yooy...pyyp.oyyo.",
            ".gOyyOgLgyooygLgpyypgOyyOg",
            "..gOOgggLgyygggLgppggLOOg.",
        ] },
        "valentine" => &Sprite { paleta: &[(b'r', 0xE03131), (b'R', 0xFF6B6B), (b'k', 0xC2255C)], manga: None, filas: &[
            "....rr.rr........rr.rr....",
            "...rRrrrrr......rRrrrrr...",
            "....rrrrr........rrrrr....",
            ".....rrr..........rrr.....",
            "......r............r......",
            "......k............k......",
            "......k............k......",
            "...kkkkkkkkkkkkkkkkkkkk...",
        ] },
        "patrias" => &Sprite { paleta: &[(b's', 0xE9D8A6), (b'S', 0xC9B37E), (b'k', 0x8A7440), (b'g', 0x2F9E44), (b'w', 0xF8F9FA), (b'r', 0xE03131)], manga: None, filas: &[
            "..........kkkkkk..........",
            ".........ksSsSsSk.........",
            "........ksSsSsSsSk........",
            "........kgggwwwrrrk.......",
            "..kkkkkkkkkkkkkkkkkkkkkk..",
            ".ksSsSsSsSsSsSsSsSsSsSsSk.",
            "kSsSsSsSsSsSsSsSsSsSsSsSsk",
        ] },
        _ => return None,
    })
}

/// La ropa de la parte de abajo del cuerpo (26 × 8). `manga` viste también los brazos.
pub fn traje(n: &str) -> Option<&'static Sprite> {
    Some(match n {
        "spring" => &Sprite { paleta: &[(b'g', 0x69DB7C), (b'G', 0x2F9E44), (b'y', 0xFFD43B), (b'p', 0xF783AC)], manga: None, filas: &[
            "....GG..............GG....",
            "....GyggggggggggggggyG....",
            "....GggggggppggggggggG....",
            "....GgggggpyypgggggggG....",
            "Gggggggggggppggggggggggggg",
            "Gggggggggggggggggggggggggg",
            "Gggggggggggggggggggggggggg",
            ".GGGGGGGGGGGGGGGGGGGGGGGG.",
        ] },
        "summer" => &Sprite { paleta: &[(b'b', 0x15AABF), (b'B', 0x0B7285), (b'c', 0xE3FAFC), (b'y', 0xFFD43B), (b'p', 0xFF8FB8), (b'o', 0xFFFFFF), (b'w', 0xE3FAFC)], manga: Some(0x15AABF), filas: &[
            "bbbbbbbbcc......ccbbbbbbbb",
            "bbybbbbbbcc....ccbbpbbbbbb",
            "byoybbpbbbcc..ccbbpopbbybb",
            "bbybbpopbbbbccbbbbbpbbyoyb",
            "bbbbbbpbbbbbwbbbbbbbbbbybb",
            "bbbpbbbbbbybbbbbbpbbbbbbbb",
            "bbpopbbbbyoybwbbpopbbbbbbb",
            ".BBBBBBBBBBBBBBBBBBBBBBBB.",
        ] },
        "autumn" => &Sprite { paleta: &[(b'm', 0x8C2F39), (b'M', 0x6D1F29), (b'z', 0xF2B134)], manga: Some(0x8C2F39), filas: &[
            "mmmmmmMmMmMmMmMmMmMmmmmmmm",
            "mmmmmmmmmmmmmmmmmmmmmmmmmm",
            "zmmmzmmmzmmmzmmmzmmmzmmmzm",
            "mzmzmzmzmzmzmzmzmzmzmzmzmz",
            "mmzmmmzmmmzmmmzmmmzmmmzmmm",
            "mmmmmmmmmmmmmmmmmmmmmmmmmm",
            "mmmmmmmmmmmmmmmmmmmmmmmmmm",
            ".MmMmMmMmMmMmMmMmMmMmMmMm.",
        ] },
        "winter" => &Sprite { paleta: &[(b'r', 0xE03131), (b'w', 0xF8F9FA), (b'd', 0x8E1B1B)], manga: None, filas: &[
            "rrrrwwrrrrwwrrrrwwrrrrwwrr",
            "rrrrwwrrrrwwrrrrwwrrrrwwrr",
            "dddddddddddddddddddddddddd",
            "...............drrrrd.....",
            "...............dwwwwd.....",
            "...............drrrrd.....",
            "...............drrrrd.....",
            "...............w.ww.w.....",
        ] },
        "christmas" => &Sprite { paleta: &[(b'G', 0x2B8A3E), (b'g', 0x69DB7C), (b'r', 0xE03131), (b'w', 0xF8F9FA), (b'y', 0xFFD43B)], manga: Some(0x2B8A3E), filas: &[
            "GGGGGGGGGGGGGGGGGGGGGGGGGG",
            "rwrwrwrwrwrwrwrwrwrwrwrwrw",
            "GGGGGGGGGGGGyGGGGGGGGGGGGG",
            "GGwGGGGGGGGgggGGGGGGGwGGGG",
            "GwwwGGGGGGgrgggGGGGGwwwGGG",
            "GGwGGGGGGgggggrGGGGGGwGGGG",
            "rwrwrwrwrwrwrwrwrwrwrwrwrw",
            ".GGGGGGGGGGGGGGGGGGGGGGGG.",
        ] },
        "halloween" => &Sprite { paleta: &[(b'o', 0xF76707), (b'O', 0xD9480F), (b'k', 0x212529), (b'y', 0xFFD43B)], manga: None, filas: &[
            "ooooooOoooooooooooOooooooo",
            "ooooooOooookoooookOooooooo",
            "ooooooOoookkkooookkkoooooo",
            "ooooooOoooooooooooOooooooo",
            "ooooooOookoookooookoOooooo",
            "ooooooOoookkkkkkkkooOooooo",
            "oooooooooooooooooooooooooo",
            ".OOOOOOOOOOOOOOOOOOOOOOOO.",
        ] },
        "muertos" => &Sprite { paleta: &[(b'k', 0x212529), (b'w', 0xF8F9FA), (b'r', 0xE03131)], manga: Some(0x212529), filas: &[
            "kkkkkkkkkkkrrkrrkkkkkkkkkk",
            "kkkkkkkkkkkkrrrkkkkkkkkkkk",
            "kkkkkkwwwwkkkkkkkwwwwkkkkk",
            "kkkkkkkkkkkkwwkkkkkkkkkkkk",
            "kkkkkkwwwwkkwwkkkwwwwkkkkk",
            "kkkkkkkkkkkkwwkkkkkkkkkkkk",
            "kkkkkkwwwwkkkkkkkwwwwkkkkk",
            ".kkkkkkkkkkkkkkkkkkkkkkkk.",
        ] },
        "valentine" => &Sprite { paleta: &[(b'p', 0xFCC2D7), (b'P', 0xF783AC), (b'r', 0xE03131)], manga: Some(0xF783AC), filas: &[
            "pppppppppppppppppppppppppp",
            "pprprppppppppppppprprppppp",
            "prrrrrppppppprprpprrrrrppp",
            "pprrrpppppppprrrpppprrrppp",
            "ppprppppppppppprppppprpppp",
            "pppppppprprppppppppppppppp",
            "pppppppprrrppppppppppppppp",
            ".PPPPPPPPPPPPPPPPPPPPPPPP.",
        ] },
        "patrias" => &Sprite { paleta: &[(b'g', 0x2F9E44), (b'w', 0xF8F9FA), (b'r', 0xE03131), (b'b', 0x8B5E3C), (b'G', 0x2B8A3E)], manga: Some(0x2F9E44), filas: &[
            "gggggggggwwwwwwwwrrrrrrrrr",
            "gggggggggwwwwwwwwrrrrrrrrr",
            "gggggggggwwwbbwwwrrrrrrrrr",
            "gggggggggwwbbbbwwrrrrrrrrr",
            "gggggggggwwwbbwwwrrrrrrrrr",
            "gggggggggwwwwwwwwrrrrrrrrr",
            "gggggggggwwwwwwwwrrrrrrrrr",
            ".GGGGGGGGwwwwwwwwrrrrrrrr.",
        ] },
        _ => return None,
    })
}

/// Los del Claudito pequeño, el del icono y el panel (16 de ancho).
pub fn gorrito(n: &str) -> Option<&'static Sprite> {
    Some(match n {
        "spring" => &Sprite { paleta: &[(b'p', 0xF783AC), (b'w', 0xFFFFFF), (b'v', 0xB197FC), (b'y', 0xFFD43B), (b'g', 0x2F9E44), (b'L', 0x69DB7C)], manga: None, filas: &[
            "................",
            "...p....w....v..",
            "..pyp..wyw..vyv.",
            "..gpggLgwgLggvg.",
        ] },
        "summer" => &Sprite { paleta: &[(b's', 0xF2D388), (b'S', 0xE0B84C), (b'k', 0xB58B2A), (b'r', 0xE03131)], manga: None, filas: &[
            "......kkkkk.....",
            ".....sSsSsSs....",
            ".....rrrrrrr....",
            ".sSsSsSsSsSsSsSs",
        ] },
        "autumn" => &Sprite { paleta: &[(b'c', 0xC68642), (b'C', 0xA5662B), (b'd', 0x6B3F16), (b's', 0x4A2C17), (b'o', 0xF76707), (b'O', 0xD9480F)], manga: None, filas: &[
            ".......ss..o....",
            "......cCcCooo...",
            "....cCcCcCcOc...",
            "..ddddddddddddd.",
        ] },
        "winter" => &Sprite { paleta: &[(b'w', 0xF8F9FA), (b'g', 0xCED4DA), (b't', 0x1C7ED6), (b'T', 0x1864AB)], manga: None, filas: &[
            ".......www......",
            "......ttttt.....",
            "....ttTttTttt...",
            "..wgwgwgwgwgwgw.",
        ] },
        "christmas" => &Sprite { paleta: &[(b'r', 0xE03131), (b'w', 0xF8F9FA)], manga: None, filas: &[
            "............ww..",
            "........rrrrw...",
            ".....rrrrrrr....",
            "..wwwwwwwwwwwww.",
        ] },
        "halloween" => &Sprite { paleta: &[(b'k', 0x212529), (b'o', 0xF76707)], manga: None, filas: &[
            "..........k.....",
            ".........kkk....",
            ".......kooooo...",
            "..kkkkkkkkkkkkk.",
        ] },
        "muertos" => &Sprite { paleta: &[(b'o', 0xF76707), (b'y', 0xFCC419), (b'g', 0x2F9E44), (b'p', 0xE64980)], manga: None, filas: &[
            "................",
            "...o....y....p..",
            "..oyo..yoy..pyp.",
            "..gogggyoygggpg.",
        ] },
        "valentine" => &Sprite { paleta: &[(b'r', 0xE03131), (b'k', 0xC2255C)], manga: None, filas: &[
            "...r.r.....r.r..",
            "...rrr.....rrr..",
            "....k.......k...",
            "..kkkkkkkkkkkkk.",
        ] },
        "patrias" => &Sprite { paleta: &[(b's', 0xE9D8A6), (b'S', 0xC9B37E), (b'k', 0x8A7440), (b'g', 0x2F9E44), (b'w', 0xF8F9FA), (b'r', 0xE03131)], manga: None, filas: &[
            "......kkkk......",
            ".....kgwrk......",
            "...kkkkkkkkk....",
            ".kSsSsSsSsSsSsk.",
        ] },
        _ => return None,
    })
}

/// Y su ropa.
pub fn trajecito(n: &str) -> Option<&'static Sprite> {
    Some(match n {
        "spring" => &Sprite { paleta: &[(b'g', 0x69DB7C), (b'G', 0x2F9E44), (b'y', 0xFFD43B), (b'p', 0xF783AC)], manga: None, filas: &[
            "...G.........G..",
            "...GgggpypgggG..",
            ".Gggggggggggggg.",
        ] },
        "summer" => &Sprite { paleta: &[(b'b', 0x15AABF), (b'c', 0xE3FAFC), (b'y', 0xFFD43B), (b'p', 0xFF8FB8)], manga: None, filas: &[
            ".bbbbcc...ccbbb.",
            ".bybbbbcccbbbpb.",
            ".bbbpbbbcbbybbb.",
        ] },
        "autumn" => &Sprite { paleta: &[(b'm', 0x8C2F39), (b'z', 0xF2B134)], manga: None, filas: &[
            ".mmmmmmmmmmmmmm.",
            ".mzmzmzmzmzmzmz.",
            ".mmmmmmmmmmmmmm.",
        ] },
        "winter" => &Sprite { paleta: &[(b'r', 0xE03131), (b'w', 0xF8F9FA), (b'd', 0x8E1B1B)], manga: None, filas: &[
            ".rrwwrrwwrrwwrr.",
            ".dddddddddddddd.",
            ".........drrd...",
        ] },
        "christmas" => &Sprite { paleta: &[(b'G', 0x2B8A3E), (b'g', 0x69DB7C), (b'r', 0xE03131), (b'w', 0xF8F9FA), (b'y', 0xFFD43B)], manga: None, filas: &[
            ".GGGGGGyGGGGGGG.",
            ".GwGGGgggGGGwGG.",
            ".rwrwrwrwrwrwrw.",
        ] },
        "halloween" => &Sprite { paleta: &[(b'o', 0xF76707), (b'k', 0x212529)], manga: None, filas: &[
            ".oooooooooooooo.",
            ".ooookoooookooo.",
            ".oooookkkkkoooo.",
        ] },
        "muertos" => &Sprite { paleta: &[(b'k', 0x212529), (b'w', 0xF8F9FA), (b'r', 0xE03131)], manga: None, filas: &[
            ".kkkkkkrrrkkkkk.",
            ".kkwwkkwwkkwwkk.",
            ".kkkkkkwwkkkkkk.",
        ] },
        "valentine" => &Sprite { paleta: &[(b'p', 0xFCC2D7), (b'r', 0xE03131)], manga: None, filas: &[
            ".pprprpppprprpp.",
            ".pprrrpppprrrpp.",
            ".ppprpppppprppp.",
        ] },
        "patrias" => &Sprite { paleta: &[(b'g', 0x2F9E44), (b'w', 0xF8F9FA), (b'r', 0xE03131), (b'k', 0x8B5E3C)], manga: None, filas: &[
            ".ggggwwwwwrrrrr.",
            ".ggggwwkwwrrrrr.",
            ".ggggwwwwwrrrrr.",
        ] },
        _ => return None,
    })
}

/// La hélice del gorro de pensar, que gira.
pub const HELICE: [&str; 5] = ["rrrrrsyyyyy", "..rrrsyyy..", ".....s.....", "..yyysrrr..", "yyyyysrrrrr"];
pub const PALETA_HELICE: &[(u8, u32)] = &[(b'r', 0xFA5252), (b'y', 0xFCC419), (b's', 0x495057)];

pub const PORTATIL: Sprite = Sprite { paleta: &[(b'k', 0x1F1F24), (b'K', 0x2B2B33), (b'w', 0xE9ECEF), (b'G', 0x3A3A42), (b'g', 0x55555F)], manga: None, filas: &[
    ".....kkkkkkkkkkkk",
    "....kKKKKKKKKKKk.",
    "...kKKKKwKKKKKk..",
    "...kKKKKKwwKKKk..",
    "..kKKKKKKKKKKk...",
    "..kKKKKKKKKKKk...",
    ".kKKKKKKKKKKk....",
    ".kkkkkkkkkkkk....",
    "gGGGGGGGGGGGGGGGg",
    ".GGGGGGGGGGGGGGG.",
] };

pub const TAZA: Sprite = Sprite { paleta: &[(b'c', 0xC9A06A), (b'w', 0xFFF4E0), (b'b', 0x4A2A17)], manga: None, filas: &[
    ".cccccc..",
    "cbbbbbbc.",
    "cwwwwwwccc",
    "cwwwwwwc.c",
    "cwwwwwwc.c",
    "cwwwwwwccc",
    ".cccccc..",
] };

pub const MARTILLO_ARRIBA: Sprite = Sprite { paleta: &[(b'g', 0xADB5BD), (b'G', 0x495057), (b'h', 0x8B5E3C), (b'H', 0x5C3A21)], manga: None, filas: &[
    "GGGGGGGG",
    "GggggggG",
    "GggggggG",
    "GGGGGGGG",
    "...hH...",
    "...hH...",
    "...hH...",
    "...hH...",
    "...hH...",
] };

pub const MARTILLO_ABAJO: Sprite = Sprite { paleta: &[(b'g', 0xADB5BD), (b'G', 0x495057), (b'h', 0x8B5E3C), (b'H', 0x5C3A21)], manga: None, filas: &[
    "......GGGG",
    "......GggG",
    "hhhhhhGggG",
    "HHHHHHGggG",
    "......GggG",
    "......GGGG",
] };

pub const LUPA: Sprite = Sprite { paleta: &[(b'k', 0x495057), (b'l', 0xA5D8FF), (b'L', 0xE7F5FF), (b'h', 0x6B4226)], manga: None, filas: &[
    ".kkkk..",
    "kLlllk.",
    "klllLk.",
    "kllllk.",
    ".kkkkh.",
    ".....hh",
    "......h",
] };

pub const PINCEL: Sprite = Sprite { paleta: &[(b'h', 0x8B5E3C), (b'm', 0xADB5BD), (b'b', 0x4C6EF5)], manga: None, filas: &[
    ".b.",
    "bbb",
    "bbb",
    ".m.",
    ".h.",
    ".h.",
    ".h.",
] };

pub const LLAMADA: Sprite = Sprite { paleta: &[(b'y', 0xFFD43B), (b'k', 0xE67700), (b't', 0x5C3D00)], manga: None, filas: &[
    ".kkkkk.",
    "kyytyyk",
    "kyytyyk",
    "kyytyyk",
    "kyyyyyk",
    "kyytyyk",
    ".kkkkk.",
    "..k....",
] };

pub const ZETA: Sprite = Sprite { paleta: &[(b'z', 0x5C7CFA)], manga: None, filas: &[
    "zzz",
    "..z",
    ".z.",
    "z..",
    "zzz",
] };

pub const ESTRELLA: Sprite = Sprite { paleta: &[(b's', 0xFFD43B)], manga: None, filas: &[
    ".s.",
    "sss",
    ".s.",
] };

pub const GOTA: Sprite = Sprite { paleta: &[(b'b', 0x74C0FC), (b'B', 0x1C7ED6)], manga: None, filas: &[
    ".B.",
    "BbB",
    "BbB",
    ".B.",
] };
