use crate::flowseal::{self, FlowsealOptions, GameFilter, IpSet, YoutubeWs};
use crate::models::ZapretEngine;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Axis {
    GameFilter,
    IpSet,
    YoutubeWs,
    DiscordFake,
    GameFake,
}

#[derive(Deserialize)]
pub(crate) struct Selection {
    pub options: FlowsealOptions,
    #[serde(default)]
    pub axes: Vec<Axis>,
}

pub(super) struct Matrix {
    base: FlowsealOptions,
    game_filters: Vec<GameFilter>,
    ip_sets: Vec<IpSet>,
    youtube_modes: Vec<YoutubeWs>,
    discord_fakes: Vec<String>,
    game_fakes: Vec<String>,
}

impl Matrix {
    pub(super) fn new(engine: ZapretEngine, choice: Selection) -> Result<Self, String> {
        let Selection { options, axes } = choice;
        options.validate_for_engine(engine)?;
        let mut fakes = vec![String::new()];
        if axes.contains(&Axis::DiscordFake) || axes.contains(&Axis::GameFake) {
            fakes.extend(flowseal::fake_files(engine)?);
        }
        Ok(Self {
            game_filters: if axes.contains(&Axis::GameFilter) {
                vec![
                    GameFilter::Disabled,
                    GameFilter::Tcp,
                    GameFilter::Udp,
                    GameFilter::All,
                ]
            } else {
                vec![options.game_filter]
            },
            ip_sets: if axes.contains(&Axis::IpSet) {
                vec![IpSet::None, IpSet::Loaded, IpSet::Any]
            } else {
                vec![options.ip_set]
            },
            youtube_modes: if engine == ZapretEngine::Zapret2 && axes.contains(&Axis::YoutubeWs) {
                vec![
                    YoutubeWs::Disabled,
                    YoutubeWs::Fake,
                    YoutubeWs::Disorder,
                    YoutubeWs::Disorder2,
                ]
            } else {
                vec![options.youtube_ws]
            },
            discord_fakes: if axes.contains(&Axis::DiscordFake) {
                fakes.clone()
            } else {
                vec![options.discord_fake.clone()]
            },
            game_fakes: if axes.contains(&Axis::GameFake) {
                fakes
            } else {
                vec![options.game_fake.clone()]
            },
            base: options,
        })
    }

    fn game_fakes_for(&self, filter: GameFilter) -> &[String] {
        if matches!(filter, GameFilter::Udp | GameFilter::All) {
            &self.game_fakes
        } else {
            std::slice::from_ref(&self.base.game_fake)
        }
    }

    pub(super) fn len(&self) -> usize {
        let game_variants: usize = self
            .game_filters
            .iter()
            .map(|filter| self.game_fakes_for(*filter).len())
            .sum();
        game_variants * self.ip_sets.len() * self.youtube_modes.len() * self.discord_fakes.len()
    }

    pub(super) fn options(&self) -> impl Iterator<Item = FlowsealOptions> + '_ {
        self.game_filters.iter().flat_map(move |&game_filter| {
            self.game_fakes_for(game_filter)
                .iter()
                .flat_map(move |game_fake| {
                    self.ip_sets.iter().flat_map(move |&ip_set| {
                        self.youtube_modes.iter().flat_map(move |&youtube_ws| {
                            self.discord_fakes
                                .iter()
                                .map(move |discord_fake| FlowsealOptions {
                                    game_filter,
                                    ip_set,
                                    youtube_ws,
                                    discord_fake: discord_fake.clone(),
                                    game_fake: game_fake.clone(),
                                    ..self.base.clone()
                                })
                        })
                    })
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_varies_only_options_relevant_to_the_active_protocol() {
        let mut matrix = Matrix::new(
            ZapretEngine::Zapret2,
            Selection {
                options: FlowsealOptions {
                    tcp_ports: "443".into(),
                    ..FlowsealOptions::default()
                },
                axes: vec![Axis::GameFilter, Axis::IpSet, Axis::YoutubeWs],
            },
        )
        .unwrap();
        assert_eq!(matrix.len(), 48);
        matrix.game_fakes.push("stun.bin".into());
        matrix.discord_fakes.push("quic.bin".into());
        let generated: Vec<_> = matrix.options().collect();
        assert_eq!(generated.len(), 144);
        assert_eq!(generated.len(), matrix.len());
        assert!(generated.iter().all(|option| option.tcp_ports == "443"));
        assert!(generated
            .iter()
            .any(|option| option.game_fake == "stun.bin"));
        assert!(generated.iter().all(|option| option.game_fake.is_empty()
            || matches!(option.game_filter, GameFilter::Udp | GameFilter::All)));
        for (index, options) in generated.iter().enumerate() {
            assert!(!generated[..index].contains(options));
        }
    }

    #[test]
    fn classic_does_not_vary_youtube_ws() {
        let matrix = Matrix::new(
            ZapretEngine::Classic,
            Selection {
                options: FlowsealOptions::default(),
                axes: vec![Axis::YoutubeWs],
            },
        )
        .unwrap();
        assert_eq!(matrix.options().count(), 1);
    }
}
