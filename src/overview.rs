use crate::{Map, Server, ServerStatus};

pub const SKY_WIDTH: f32 = 1290.;
pub const SKY_HEIGHT: f32 = 558.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

pub struct Dome<'a> {
    pub server: &'a Server,
    pub seat: Seat,
    pub svg_path: String,
}

const fn seat(x: f32, y: f32, radius: f32) -> Seat {
    Seat { x, y, radius }
}

const SEATS_LARGEST_FIRST: [&[Seat]; 6] = [
    &[],
    &[seat(560., 250., 120.)],
    &[seat(320., 180., 100.), seat(840., 355., 74.)],
    &[
        seat(240., 325., 98.),
        seat(905., 235., 82.),
        seat(535., 125., 56.),
    ],
    &[
        seat(765., 215., 96.),
        seat(215., 175., 84.),
        seat(440., 390., 60.),
        seat(1040., 115., 48.),
    ],
    &[
        seat(600., 335., 90.),
        seat(155., 290., 84.),
        seat(1000., 265., 66.),
        seat(385., 115., 50.),
        seat(815., 110., 46.),
    ],
];

pub fn dome_layout(servers: &[Server]) -> Vec<Dome<'_>> {
    let favorites = servers.iter().filter(|server| server.favorite);
    let running = servers
        .iter()
        .filter(|server| !server.favorite && matches!(server.status, ServerStatus::Running { .. }));
    let selected: Vec<_> = favorites
        .chain(running)
        .take(SEATS_LARGEST_FIRST.len() - 1)
        .collect();
    let seats = SEATS_LARGEST_FIRST[selected.len()];

    selected
        .into_iter()
        .zip(seats.iter().copied())
        .map(|(server, seat)| Dome {
            server,
            seat,
            svg_path: dome_svg_path(server, seat.radius),
        })
        .collect()
}

pub fn dome_svg_path(server: &Server, radius: f32) -> String {
    let map = match &server.map {
        Map::TheIsland => "the-island",
        Map::Ragnarok => "ragnarok",
        Map::ScorchedEarth => "scorched-earth",
        Map::Aberration => "aberration",
        Map::TheCenter => "the-center",
        Map::Other(_) => "other",
    };
    let status = match server.status {
        ServerStatus::Running { .. } => "running",
        ServerStatus::Stopped => "stopped",
        ServerStatus::RunningError => "error-running",
        ServerStatus::StoppedError => "error-stopped",
    };
    let size = if radius >= 70. { "l" } else { "s" };
    format!("stella/domes/{map}-{status}-{size}.svg")
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui_kit::AssetSource as _;

    use super::*;
    use crate::{Participation, ServerId, assets::StellaAssets};

    const RUNNING: ServerStatus = ServerStatus::Running {
        uptime: Duration::ZERO,
    };

    fn server(id: u64, status: ServerStatus, favorite: bool) -> Server {
        Server {
            id: ServerId(id),
            session_name: id.to_string(),
            cluster_name: None,
            status,
            map: Map::TheIsland,
            participation: Participation::Offline,
            last_save: None,
            last_backup: None,
            memory_gb: None,
            folder_gb: None,
            location: Default::default(),
            favorite,
            settings: Default::default(),
        }
    }

    #[test]
    fn places_one_to_five_domes_in_the_specified_seats_and_sizes() {
        let servers: Vec<_> = (1..=6).map(|id| server(id, RUNNING, false)).collect();
        let expected: [&[(f32, f32, f32, &str)]; 6] = [
            &[],
            &[(560., 250., 120., "l")],
            &[(320., 180., 100., "l"), (840., 355., 74., "l")],
            &[
                (240., 325., 98., "l"),
                (905., 235., 82., "l"),
                (535., 125., 56., "s"),
            ],
            &[
                (765., 215., 96., "l"),
                (215., 175., 84., "l"),
                (440., 390., 60., "s"),
                (1040., 115., 48., "s"),
            ],
            &[
                (600., 335., 90., "l"),
                (155., 290., 84., "l"),
                (1000., 265., 66., "s"),
                (385., 115., 50., "s"),
                (815., 110., 46., "s"),
            ],
        ];

        for registered in 0..=servers.len() {
            let seats = expected[registered.min(5)];
            let layout = dome_layout(&servers[..registered]);
            assert_eq!(layout.len(), seats.len());
            for (index, (dome, &(x, y, radius, size))) in layout.iter().zip(seats).enumerate() {
                assert_eq!(dome.server.id, servers[index].id);
                assert_eq!(dome.seat, Seat { x, y, radius });
                assert_eq!(
                    dome.svg_path,
                    format!("stella/domes/the-island-running-{size}.svg")
                );
            }
        }
    }

    #[test]
    fn reserves_no_seats_for_nonfavorite_stopped_or_error_servers() {
        let servers = [
            server(1, ServerStatus::Stopped, false),
            server(2, ServerStatus::RunningError, false),
            server(3, ServerStatus::StoppedError, false),
            server(4, RUNNING, false),
            server(5, ServerStatus::StoppedError, true),
            server(6, RUNNING, true),
            server(7, ServerStatus::RunningError, true),
            server(8, ServerStatus::Stopped, true),
            server(9, RUNNING, false),
        ];
        assert!(dome_layout(&servers[..3]).is_empty());
        let one = dome_layout(&servers[..4]);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].server.id, ServerId(4));
        assert_eq!(one[0].seat.radius, 120.);

        let layout = dome_layout(&servers);
        let ids: Vec<_> = layout.iter().map(|dome| dome.server.id.0).collect();
        assert_eq!(ids, [5, 6, 7, 8, 4]);
    }

    #[test]
    fn chooses_embedded_svgs_for_maps_and_statuses_at_both_sizes() {
        let maps = [
            (Map::TheIsland, "the-island"),
            (Map::Ragnarok, "ragnarok"),
            (Map::ScorchedEarth, "scorched-earth"),
            (Map::Aberration, "aberration"),
            (Map::TheCenter, "the-center"),
            (Map::Other("Extinction".into()), "other"),
            (Map::Other("Modded Ragnarok".into()), "other"),
        ];
        let statuses = [
            (RUNNING, "running"),
            (ServerStatus::Stopped, "stopped"),
            (ServerStatus::RunningError, "error-running"),
            (ServerStatus::StoppedError, "error-stopped"),
        ];
        for (map, map_slug) in maps {
            for (status, status_slug) in statuses {
                let servers = [1, 2, 3].map(|id| Server {
                    map: map.clone(),
                    ..server(id, status, true)
                });
                let layout = dome_layout(&servers);
                for (dome, size) in layout.iter().zip(["l", "l", "s"]) {
                    let path = format!("stella/domes/{map_slug}-{status_slug}-{size}.svg");
                    assert_eq!(dome.svg_path, path);
                    assert!(matches!(StellaAssets.load(&path), Ok(Some(_))), "{path}");
                }
            }
        }
    }
}
