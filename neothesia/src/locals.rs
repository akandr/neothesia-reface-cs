use std::sync::LazyLock;

static LOCAL: LazyLock<String> = LazyLock::new(|| {
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());
    // sys_locale says that this is suposed to be a BCP 47 tag, so I supose this split is fine
    // eg. "pl-PL" -> "pl"
    locale.split('-').next().unwrap_or("en").to_lowercase()
});

pub mod menu {
    use super::LOCAL;

    pub fn exit_question() -> String {
        match LOCAL.as_str() {
            "pl" => "Czy chcesz wyjść?".into(),
            "de" => "Möchtest Du die App verlassen?".into(),
            "zh" => "确定要退出吗？".into(),
            _ => "Do you want to exit?".into(),
        }
    }

    pub fn no() -> String {
        match LOCAL.as_str() {
            "pl" => "Nie".into(),
            "de" => "Nein".into(),
            "zh" => "否".into(),
            _ => "No".into(),
        }
    }

    pub fn yes() -> String {
        match LOCAL.as_str() {
            "pl" => "Tak".into(),
            "de" => "Ja".into(),
            "zh" => "是".into(),
            _ => "Yes".into(),
        }
    }

    pub fn loading() -> String {
        match LOCAL.as_str() {
            "pl" => "Ładowanie...".into(),
            "de" => "Wird geladen...".into(),
            "zh" => "正在加载…".into(),
            _ => "Loading...".into(),
        }
    }

    pub fn select_file() -> String {
        match LOCAL.as_str() {
            "pl" => "Wybierz plik".into(),
            "de" => "Datei auswählen".into(),
            "zh" => "选择文件".into(),
            _ => "Select File".into(),
        }
    }

    pub fn songs() -> String {
        match LOCAL.as_str() {
            "pl" => "Piosenki".into(),
            _ => "Songs".into(),
        }
    }

    pub fn choose_folder() -> String {
        match LOCAL.as_str() {
            "pl" => "Wybierz folder z piosenkami".into(),
            _ => "Choose a folder with songs".into(),
        }
    }

    pub fn easy() -> String {
        match LOCAL.as_str() {
            "pl" => "łatwe".into(),
            _ => "easy".into(),
        }
    }

    pub fn practice() -> String {
        match LOCAL.as_str() {
            "pl" => "Trudne miejsca".into(),
            _ => "Hard parts".into(),
        }
    }

    pub fn tempo(percent: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Tempo {percent}%"),
            _ => format!("Speed {percent}%"),
        }
    }

    /// For somebody who has no name yet
    pub fn player(id: usize) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Gracz {}", id + 1),
            _ => format!("Player {}", id + 1),
        }
    }

    pub fn who_plays() -> String {
        match LOCAL.as_str() {
            "pl" => "Kto gra?".into(),
            _ => "Who is playing?".into(),
        }
    }

    pub fn new_player() -> String {
        match LOCAL.as_str() {
            "pl" => "Nowy gracz".into(),
            _ => "New player".into(),
        }
    }

    pub fn type_name() -> String {
        match LOCAL.as_str() {
            "pl" => "Wpisz imię i naciśnij Enter".into(),
            _ => "Type a name and press Enter".into(),
        }
    }

    pub fn rename() -> String {
        match LOCAL.as_str() {
            "pl" => "Zmień imię".into(),
            _ => "Rename".into(),
        }
    }

    pub fn remove() -> String {
        match LOCAL.as_str() {
            "pl" => "Usuń".into(),
            _ => "Remove".into(),
        }
    }

    pub fn remove_for_sure() -> String {
        match LOCAL.as_str() {
            "pl" => "Tak, usuń".into(),
            _ => "Yes, remove".into(),
        }
    }

    pub fn remove_question(name: &str) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Usunąć: {name}?"),
            _ => format!("Remove {name}?"),
        }
    }

    pub fn character_and_hat() -> String {
        match LOCAL.as_str() {
            "pl" => "Postać i czapka".into(),
            _ => "Character and hat".into(),
        }
    }

    pub fn settings() -> String {
        match LOCAL.as_str() {
            "pl" => "Ustawienia".into(),
            "de" => "Einstellungen".into(),
            "zh" => "设置".into(),
            _ => "Settings".into(),
        }
    }

    pub fn exit() -> String {
        match LOCAL.as_str() {
            "pl" => "Wyjdź".into(),
            "de" => "Beenden".into(),
            "zh" => "退出".into(),
            _ => "Exit".into(),
        }
    }

    pub fn freeplay() -> String {
        match LOCAL.as_str() {
            "pl" => "Swobodna gra".into(),
            "de" => "Freies Spiel".into(),
            "zh" => "自由演奏".into(),
            _ => "FreePlay".into(),
        }
    }

    pub fn play() -> String {
        match LOCAL.as_str() {
            "pl" => "Graj".into(),
            "de" => "Abspielen".into(),
            "zh" => "播放".into(),
            _ => "Play".into(),
        }
    }

    pub fn tracks() -> String {
        match LOCAL.as_str() {
            "pl" => "Ścieżki".into(),
            "de" => "Stücke".into(),
            "zh" => "音轨".into(),
            _ => "Tracks".into(),
        }
    }

    pub fn echo_game() -> String {
        match LOCAL.as_str() {
            "pl" => "Powtórz melodię".into(),
            _ => "Repeat the Tune".into(),
        }
    }

    pub fn duet() -> String {
        match LOCAL.as_str() {
            "pl" => "We dwoje".into(),
            _ => "Two Players".into(),
        }
    }

    pub fn both_hands() -> String {
        match LOCAL.as_str() {
            "pl" => "Obie ręce".into(),
            _ => "Both Hands".into(),
        }
    }

    pub fn boss() -> String {
        match LOCAL.as_str() {
            "pl" => "Boss".into(),
            _ => "Boss Fight".into(),
        }
    }
}

pub mod freeplay {
    use super::LOCAL;
    use std::path::Path;

    pub fn no_note_events_recorded() -> String {
        match LOCAL.as_str() {
            "pl" => "Nie nagrano żadnych nut".into(),
            "de" => "Keine Notenereignisse aufgezeichnet".into(),
            "zh" => "未录到任何音符".into(),
            _ => "No note events recorded".into(),
        }
    }

    pub fn failed_to_write_midi_file() -> String {
        match LOCAL.as_str() {
            "pl" => "Nie udało się zapisać pliku MIDI".into(),
            "de" => "MIDI-Datei konnte nicht geschrieben werden".into(),
            "zh" => "无法写入 MIDI 文件".into(),
            _ => "Failed to write MIDI file".into(),
        }
    }

    pub fn recording(seconds: f32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Nagrywanie {seconds:.1}s"),
            "de" => format!("Aufnahme läuft ({seconds:.1} s)"),
            "zh" => format!("正在录制 {seconds:.1} 秒"),
            _ => format!("Recording {seconds:.1}s"),
        }
    }

    pub fn recorded(seconds: f32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Nagrano {seconds:.1}s"),
            "de" => format!("Aufnahme abgeschlossen ({seconds:.1} s)"),
            "zh" => format!("已录制 {seconds:.1} 秒"),
            _ => format!("Recorded {seconds:.1}s"),
        }
    }

    pub fn saved_recording_to(path: &Path) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Zapisano nagranie w {}", path.display()),
            "de" => format!("Aufnahme gespeichert unter: {}", path.display()),
            "zh" => format!("录制文件已保存至 {}", path.display()),
            _ => format!("Saved recording to {}", path.display()),
        }
    }
}

pub mod settings {
    use super::LOCAL;

    pub fn output() -> String {
        match LOCAL.as_str() {
            "pl" => "Wyjście".into(),
            "de" => "Ausgang".into(),
            "zh" => "输出".into(),
            _ => "Output".into(),
        }
    }

    pub fn input() -> String {
        match LOCAL.as_str() {
            "pl" => "Wejście".into(),
            "de" => "Eingang".into(),
            "zh" => "输入".into(),
            _ => "Input".into(),
        }
    }

    pub fn note_range() -> String {
        match LOCAL.as_str() {
            "pl" => "Zakres nut".into(),
            "de" => "Notenumfang".into(),
            "zh" => "音域".into(),
            _ => "Note Range".into(),
        }
    }

    pub fn keyboard_size() -> String {
        match LOCAL.as_str() {
            "pl" => "Rozmiar klawiatury".into(),
            "de" => "Tastaturgröße".into(),
            "zh" => "键盘规格".into(),
            _ => "Keyboard Size".into(),
        }
    }

    pub fn keys(count: u8) -> String {
        match LOCAL.as_str() {
            "pl" => format!("{count} klawiszy"),
            "de" => format!("{count} Tasten"),
            "zh" => format!("{count} 键"),
            _ => format!("{count} Keys"),
        }
    }

    pub fn custom() -> String {
        match LOCAL.as_str() {
            "pl" => "Własny".into(),
            "de" => "Eigene".into(),
            "zh" => "自定义".into(),
            _ => "Custom".into(),
        }
    }

    pub fn range_start() -> String {
        match LOCAL.as_str() {
            "pl" => "Początek".into(),
            "de" => "Start".into(),
            "zh" => "最低音".into(),
            _ => "Start".into(),
        }
    }

    pub fn range_end() -> String {
        match LOCAL.as_str() {
            "pl" => "Koniec".into(),
            "de" => "Ende".into(),
            "zh" => "最高音".into(),
            _ => "End".into(),
        }
    }

    pub fn waterfall() -> String {
        match LOCAL.as_str() {
            "pl" => "Wodospad".into(),
            "de" => "Wasserfall".into(),
            "zh" => "瀑布流".into(),
            _ => "Waterfall".into(),
        }
    }

    pub fn keyboard() -> String {
        match LOCAL.as_str() {
            "pl" => "Klawiatura".into(),
            "de" => "Tastatur".into(),
            "zh" => "键盘".into(),
            _ => "Keyboard".into(),
        }
    }

    pub fn octave_lines() -> String {
        match LOCAL.as_str() {
            "pl" => "Linie oktaw".into(),
            "de" => "Oktavlinien".into(),
            "zh" => "八度辅助线".into(),
            _ => "Octave Lines".into(),
        }
    }

    pub fn octave_lines_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Pionowe linie przy każdym C i F, ułatwiające odnalezienie klawiszy".into(),
            "de" => "Vertikale Linien bei jedem C und F zur Orientierung".into(),
            "zh" => "在每个 C 和 F 键处显示竖线，方便定位琴键".into(),
            _ => "Vertical lines at every C and F to help you find keys".into(),
        }
    }

    pub fn bar_lines() -> String {
        match LOCAL.as_str() {
            "pl" => "Linie taktów".into(),
            "de" => "Taktstriche".into(),
            "zh" => "小节线".into(),
            _ => "Bar Lines".into(),
        }
    }

    pub fn bar_lines_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Pozioma linia na początku każdego taktu".into(),
            "de" => "Horizontale Linie am Anfang jedes Takts".into(),
            "zh" => "在每小节开始处显示横线".into(),
            _ => "Horizontal line at the start of each measure".into(),
        }
    }

    pub fn note_names() -> String {
        match LOCAL.as_str() {
            "pl" => "Nazwy nut".into(),
            "de" => "Notennamen".into(),
            "zh" => "音名".into(),
            _ => "Note Names".into(),
        }
    }

    pub fn note_names_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Wyświetlaj nazwę nuty na każdej opadającej nucie".into(),
            "de" => "Notennamen auf jeder fallenden Note anzeigen".into(),
            "zh" => "在每个下落的音符上显示音名".into(),
            _ => "Show the note name on each falling note".into(),
        }
    }

    pub fn naming_style() -> String {
        match LOCAL.as_str() {
            "pl" => "Styl nazw".into(),
            "de" => "Benennungsstil".into(),
            "zh" => "标记方式".into(),
            _ => "Naming Style".into(),
        }
    }

    pub fn naming_style_keyboard_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Wybierz sposób nazywania klawiszy".into(),
            "de" => "Wähle, wie die Tasten beschriftet werden".into(),
            "zh" => "选择琴键的标记方式".into(),
            _ => "Choose how the keys are labeled".into(),
        }
    }

    pub fn naming_style_waterfall_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Wybierz sposób nazywania opadających nut".into(),
            "de" => "Wähle, wie fallende Noten beschriftet werden".into(),
            "zh" => "选择下落音符的标记方式".into(),
            _ => "Choose how falling notes are labeled".into(),
        }
    }

    pub fn note_naming_octaves() -> String {
        match LOCAL.as_str() {
            "pl" => "Oktawy".into(),
            "de" => "Oktaven".into(),
            "zh" => "八度标记（C3、C4、C5）".into(),
            _ => "Octaves".into(),
        }
    }

    pub fn note_naming_letters() -> String {
        match LOCAL.as_str() {
            "pl" => "Angielskie nazwy nut (C, C#, D)".into(),
            "de" => "Englische Notennamen (C, C#, D)".into(),
            "zh" => "字母音名（C、C#、D）".into(),
            _ => "English Note Names (C, C#, D)".into(),
        }
    }

    pub fn note_naming_solfege() -> String {
        match LOCAL.as_str() {
            "pl" => "Solfeż (Do, Di, Mi)".into(),
            "de" => "Solfège (Do, Di, Mi)".into(),
            "zh" => "半音阶唱名（Do、Di、Re）".into(),
            _ => "Solfege (Do, Di, Mi)".into(),
        }
    }

    pub fn note_naming_latin() -> String {
        match LOCAL.as_str() {
            "pl" => "Łacińskie (Do, Re, Mi)".into(),
            "de" => "Lateinisch (Do, Re, Mi)".into(),
            "zh" => "拉丁唱名（Do、Re、Mi）".into(),
            _ => "Latin (Do, Re, Mi)".into(),
        }
    }

    pub fn key_glow() -> String {
        match LOCAL.as_str() {
            "pl" => "Poświata klawiszy".into(),
            "de" => "Tastenleuchten".into(),
            "zh" => "琴键高亮".into(),
            _ => "Key Glow".into(),
        }
    }

    pub fn key_glow_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Podświetlaj klawisze podczas gry".into(),
            "de" => "Tasten beim Spielen aufleuchten lassen".into(),
            "zh" => "高亮显示按下的琴键".into(),
            _ => "Light up keys as they are played".into(),
        }
    }

    pub fn party_stage() -> String {
        match LOCAL.as_str() {
            "pl" => "Impreza".into(),
            _ => "Party Stage".into(),
        }
    }

    pub fn party_stage_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Zipek i ekipa kibicują podczas gry".into(),
            _ => "Zipek and the crew cheer while you play".into(),
        }
    }

    pub fn chord_name() -> String {
        match LOCAL.as_str() {
            "pl" => "Nazwa akordu".into(),
            "de" => "Akkordname".into(),
            "zh" => "和弦名称".into(),
            _ => "Chord Name".into(),
        }
    }

    pub fn chord_name_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Wyświetlaj nazwę granego akordu nad klawiszami".into(),
            "de" => "Gespielten Akkord über den Tasten anzeigen".into(),
            "zh" => "在琴键上方显示当前演奏的和弦名称".into(),
            _ => "Name the chord you are playing above the keys".into(),
        }
    }

    pub fn soundfont() -> String {
        match LOCAL.as_str() {
            "pl" => "SoundFont".into(),
            "de" => "SoundFont".into(),
            "zh" => "SoundFont".into(),
            _ => "SoundFont".into(),
        }
    }

    pub fn select_file() -> String {
        match LOCAL.as_str() {
            "pl" => "Wybierz plik".into(),
            "de" => "Datei auswählen".into(),
            "zh" => "选择文件".into(),
            _ => "Select File".into(),
        }
    }

    pub fn audio_gain() -> String {
        match LOCAL.as_str() {
            "pl" => "Wzmocnienie dźwięku".into(),
            "de" => "Audio-Verstärkung".into(),
            "zh" => "音频增益".into(),
            _ => "Audio Gain".into(),
        }
    }

    pub fn velocity_range() -> String {
        match LOCAL.as_str() {
            "pl" => "Zakres siły nacisku".into(),
            "de" => "Anschlagstärke-Bereich".into(),
            "zh" => "力度范围".into(),
            _ => "Velocity Range".into(),
        }
    }

    pub fn velocity_range_subtitle(min: u8, max: u8) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Najciszej {min}%, najgłośniej {max}%"),
            "de" => format!("Leiseste {min}%, lauteste {max}%"),
            "zh" => format!("最小力度 {min}%，最大力度 {max}%"),
            _ => format!("Softest {min}%, hardest {max}%"),
        }
    }

    pub fn separate_channels() -> String {
        match LOCAL.as_str() {
            "pl" => "Oddzielne kanały".into(),
            "de" => "Kanäle trennen".into(),
            "zh" => "独立 MIDI 通道".into(),
            _ => "Separate Channels".into(),
        }
    }

    pub fn separate_channels_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Przypisz osobny kanał MIDI do każdej ścieżki".into(),
            "de" => "Jeder Spur einen eigenen MIDI-Kanal zuweisen".into(),
            "zh" => "为每条音轨分配独立的 MIDI 通道".into(),
            _ => "Assign different MIDI channel to each track".into(),
        }
    }

    pub fn auto_detect() -> String {
        match LOCAL.as_str() {
            "pl" => "Automatyczne wykrywanie".into(),
            "de" => "Automatische Erkennung".into(),
            "zh" => "自动检测".into(),
            _ => "Auto-detect".into(),
        }
    }

    pub fn auto_detect_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Automatycznie wykryj zakres podłączonej klawiatury".into(),
            "de" => "Tonumfang vom angeschlossenen Keyboard automatisch erkennen".into(),
            "zh" => "自动检测所连接键盘的音域".into(),
            _ => "Auto-detect range from connected keyboard".into(),
        }
    }

    pub fn detect() -> String {
        match LOCAL.as_str() {
            "pl" => "Wykryj".into(),
            "de" => "Erkennen".into(),
            "zh" => "检测".into(),
            _ => "Detect".into(),
        }
    }

    pub fn detection_subtitle() -> String {
        match LOCAL.as_str() {
            "pl" => "Naciśnij skrajnie lewy i skrajnie prawy klawisz na klawiaturze...".into(),
            "de" => {
                "Spiele die ganz linke und die ganz rechts liegende Taste auf Deinem Keyboard..."
                    .into()
            }
            "zh" => "请分别按下键盘最左侧和最右侧的琴键".into(),
            _ => "Play the far-left and far-right key on your keyboard...".into(),
        }
    }

    pub fn cancel() -> String {
        match LOCAL.as_str() {
            "pl" => "Anuluj".into(),
            "de" => "Abbrechen".into(),
            "zh" => "取消".into(),
            _ => "Cancel".into(),
        }
    }

    pub fn detection_in_progress(step: usize, total: usize) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Wykrywanie w toku... Krok {step}/{total}"),
            "de" => format!("Erkennung läuft... Schritt {step}/{total}"),
            "zh" => format!("正在检测音域（{step}/{total}）"),
            _ => format!("Detection in progress... Step {step}/{total}"),
        }
    }
}

pub fn is_polish() -> bool {
    LOCAL.as_str() == "pl"
}

pub mod playing {
    use super::LOCAL;

    pub fn sound(name: &str) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Brzmienie: {name}"),
            _ => format!("Sound: {name}"),
        }
    }

    /// Whatever is set on the panel of the synthesizer
    pub fn own_sound() -> String {
        match LOCAL.as_str() {
            "pl" => "Z suwaków".into(),
            _ => "From sliders".into(),
        }
    }

    pub fn input_lost() -> String {
        match LOCAL.as_str() {
            "pl" => "Klawiatura odłączona".into(),
            _ => "Keyboard disconnected".into(),
        }
    }

    pub fn input_restored() -> String {
        match LOCAL.as_str() {
            "pl" => "Klawiatura podłączona".into(),
            _ => "Keyboard connected".into(),
        }
    }

    pub fn check_octave() -> String {
        match LOCAL.as_str() {
            "pl" => "Inna oktawa! Sprawdź suwak OCTAVE".into(),
            _ => "Different octave! Check the octave switch".into(),
        }
    }

    pub fn band(volume: u8) -> String {
        match LOCAL.as_str() {
            "pl" => format!(
                "Zespół: {}",
                ["cisza", "cicho", "średnio", "głośno"][volume as usize % 4]
            ),
            _ => format!(
                "Band: {}",
                ["off", "quiet", "medium", "loud"][volume as usize % 4]
            ),
        }
    }

    pub fn no_sound() -> String {
        match LOCAL.as_str() {
            "pl" => "Komputer nie może teraz grać dźwięku".into(),
            _ => "The computer cannot play sound right now".into(),
        }
    }

    pub fn duet_hint() -> String {
        match LOCAL.as_str() {
            "pl" => "Niebieski gra po lewej, pomarańczowy po prawej".into(),
            _ => "Blue plays on the left, orange on the right".into(),
        }
    }

    pub fn speed(speed: f32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Prędkość: {speed}"),
            "de" => format!("Geschwindigkeit: {speed}"),
            "zh" => format!("播放速度：{speed}"),
            _ => format!("Speed: {speed}"),
        }
    }

    pub fn animation_speed(speed: f32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Prędkość animacji: {speed}"),
            "de" => format!("Animationsgeschwindigkeit: {speed}"),
            "zh" => format!("动画速度：{speed}"),
            _ => format!("Animation Speed: {speed}"),
        }
    }

    pub fn offset(offset: f32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Przesunięcie: {offset}"),
            "de" => format!("Offset: {offset}"),
            "zh" => format!("偏移：{offset}"),
            _ => format!("Offset: {offset}"),
        }
    }
}

pub mod party {
    use super::LOCAL;

    pub fn again() -> String {
        match LOCAL.as_str() {
            "pl" => "Jeszcze raz".into(),
            _ => "Once more".into(),
        }
    }

    pub fn choose_song() -> String {
        match LOCAL.as_str() {
            "pl" => "Inna piosenka".into(),
            _ => "Another song".into(),
        }
    }

    pub fn practice() -> String {
        match LOCAL.as_str() {
            "pl" => "Ćwicz trudne".into(),
            _ => "Practice".into(),
        }
    }

    pub fn practice_hint() -> String {
        match LOCAL.as_str() {
            "pl" => "Teraz tylko trudne miejsca, najpierw powoli".into(),
            _ => "Only the difficult parts now, slowly at first".into(),
        }
    }

    pub fn practice_again() -> String {
        match LOCAL.as_str() {
            "pl" => "Prawie! Jeszcze raz".into(),
            _ => "Almost! Once more".into(),
        }
    }

    pub fn practice_faster() -> String {
        match LOCAL.as_str() {
            "pl" => "Super! Teraz trochę szybciej".into(),
            _ => "Great! A bit faster now".into(),
        }
    }

    pub fn practice_slower() -> String {
        match LOCAL.as_str() {
            "pl" => "Spokojnie, trochę wolniej".into(),
            _ => "Easy, a bit slower".into(),
        }
    }

    pub fn practice_learned() -> String {
        match LOCAL.as_str() {
            "pl" => "Umiesz to! Następne miejsce".into(),
            _ => "You got it! The next part".into(),
        }
    }

    pub fn practice_skipped() -> String {
        match LOCAL.as_str() {
            "pl" => "Wrócimy do tego później, następne miejsce".into(),
            _ => "We will come back to it later, the next part".into(),
        }
    }

    pub fn practice_done() -> String {
        match LOCAL.as_str() {
            "pl" => "Koniec ćwiczeń, teraz cała piosenka!".into(),
            _ => "Well practiced, now the whole song!".into(),
        }
    }

    pub fn new_record() -> String {
        match LOCAL.as_str() {
            "pl" => "Nowy rekord!".into(),
            _ => "New record!".into(),
        }
    }

    pub fn guru() -> String {
        match LOCAL.as_str() {
            "pl" => "Nuta nie znaleziona.  Naciśnij właściwy klawisz.".into(),
            _ => "Note not found.  Press the right key to continue.".into(),
        }
    }

    pub fn practice_status((part, parts): (usize, usize), speed: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Trening {part}/{parts}   Tempo {speed}%"),
            _ => format!("Practice {part}/{parts}   Speed {speed}%"),
        }
    }

    pub fn reward(id: &str) -> String {
        let is_polish = LOCAL.as_str() == "pl";
        let name = match id {
            "zipek" => "Zipek",
            "bum" => "Bum",
            "nutka" => "Nutka",
            "kotek" if is_polish => "kotek",
            "kotek" => "the cat",
            "bit" if is_polish => "robot Bit",
            "bit" => "Bit the robot",
            "dino" if is_polish => "dinozaur",
            "dino" => "the dinosaur",
            "party" if is_polish => "czapeczka urodzinowa",
            "party" => "a party hat",
            "cap" if is_polish => "czapka z daszkiem",
            "cap" => "a cap",
            "cowboy" if is_polish => "kapelusz kowboja",
            "cowboy" => "a cowboy hat",
            "wizard" if is_polish => "kapelusz czarodzieja",
            "wizard" => "a wizard hat",
            "crown" if is_polish => "korona",
            "crown" => "a crown",
            "cosmo" if is_polish => "hełm kosmonauty",
            "cosmo" => "a space helmet",
            id => id,
        };
        if is_polish {
            format!("Nagroda: {name}!")
        } else {
            format!("You got {name}!")
        }
    }

    pub fn next_reward(missing: u32) -> String {
        match (LOCAL.as_str(), missing) {
            ("pl", 1) => "Do nagrody brakuje 1 gwiazdki".into(),
            ("pl", _) => format!("Do nagrody brakuje {missing} gwiazdek"),
            (_, 1) => "1 star to the next reward".into(),
            _ => format!("{missing} stars to the next reward"),
        }
    }

    /// The font has no Polish letters, nor small ones
    pub fn scroller(title: &str, author: &str, player: &str, others: &[String]) -> String {
        let is_polish = LOCAL.as_str() == "pl";
        let mut text = format!("*** {title} ***   ");
        if !author.is_empty() {
            text += &format!("{author}   ");
        }
        if !player.is_empty() {
            let plays = if is_polish {
                "Na klawiszach"
            } else {
                "On the keys"
            };
            text += &format!("{plays}: {player} !!!   ");
        }
        if !others.is_empty() {
            let greetings = if is_polish {
                "Pozdrowienia dla"
            } else {
                "Greetings to"
            };
            text += &format!("{greetings}: {}   ", others.join(", "));
        }
        text += if is_polish {
            "Pozdro dla wszystkich ze sceny ...   37 klawiszy, 8 głosów, zero litości ...   Nie patrz na scroller, patrz na nuty !!!"
        } else {
            "Hello to everyone on the scene ...   37 keys, 8 voices, no mercy ...   Do not read this, watch the notes !!!"
        };
        text
    }

    pub fn points(points: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("{points} pkt"),
            _ => format!("{points} pts"),
        }
    }

    pub fn combo(combo: u32, multiplier: u32) -> String {
        match multiplier {
            1 => format!("Combo {combo}"),
            _ => format!("Combo {combo}  x{multiplier}"),
        }
    }

    pub fn cheer(level: u32) -> String {
        match (LOCAL.as_str(), level) {
            ("pl", 0) => "Super!".into(),
            ("pl", 1) => "Turbo!".into(),
            ("pl", _) => "Mistrzostwo!".into(),
            (_, 0) => "Great!".into(),
            (_, 1) => "Turbo!".into(),
            (_, _) => "Unstoppable!".into(),
        }
    }

    pub fn villain() -> String {
        match LOCAL.as_str() {
            "pl" => "Profesor Fałsz!".into(),
            _ => "Professor Fałsz!".into(),
        }
    }

    pub fn finished() -> String {
        match LOCAL.as_str() {
            "pl" => "Brawo!".into(),
            _ => "Well done!".into(),
        }
    }

    pub fn summary(points: u32, hits: u32, best_combo: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("{points} pkt   Trafione: {hits}   Combo: {best_combo}"),
            _ => format!("{points} pts   Hits: {hits}   Combo: {best_combo}"),
        }
    }

    pub fn player(player: usize, points: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Gracz {player}: {points} pkt"),
            _ => format!("Player {player}: {points} pts"),
        }
    }

    pub fn boss_defeated() -> String {
        match LOCAL.as_str() {
            "pl" => "Boss pokonany!".into(),
            _ => "Boss defeated!".into(),
        }
    }

    pub fn boss_escaped() -> String {
        match LOCAL.as_str() {
            "pl" => "Boss uciekł! Rewanż?".into(),
            _ => "The boss got away! Rematch?".into(),
        }
    }
}

pub mod echo {
    use super::LOCAL;

    pub fn listen() -> String {
        match LOCAL.as_str() {
            "pl" => "Posłuchaj...".into(),
            _ => "Listen...".into(),
        }
    }

    pub fn listen_again() -> String {
        match LOCAL.as_str() {
            "pl" => "Jeszcze raz, posłuchaj...".into(),
            _ => "Once more, listen...".into(),
        }
    }

    pub fn your_turn() -> String {
        match LOCAL.as_str() {
            "pl" => "Teraz Ty!".into(),
            _ => "Your turn!".into(),
        }
    }

    pub fn round(round: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Runda {round}"),
            _ => format!("Round {round}"),
        }
    }

    pub fn record(notes: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Rekord: {notes}"),
            _ => format!("Best: {notes}"),
        }
    }

    pub fn new_record(notes: u32) -> String {
        match LOCAL.as_str() {
            "pl" => format!("Nowy rekord: {notes}!"),
            _ => format!("New best: {notes}!"),
        }
    }
}
