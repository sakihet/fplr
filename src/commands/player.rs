use deunicode::deunicode;

use crate::api::FplClient;
use crate::error::Result;
use crate::models::{Element, Position, SortBy};
use crate::utils::region_helpers::find_region_id;
use crate::utils::team_helpers::{create_team_short_name_map, find_team_ids_by_name};
use crate::utils::{constants::*, formatters::*};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct PlayerFilterArgs {
    pub sort: SortBy,
    pub position: Option<Position>,
    pub limit: usize,
    pub team: Option<String>,
    pub name: Option<String>,
    pub region: Option<String>,
    pub min_cost: Option<f64>,
    pub max_cost: Option<f64>,
    pub available: bool,
    pub max_sel: Option<f64>,
}

pub async fn handle_player(args: PlayerFilterArgs) -> Result<()> {
    let data = FplClient::fetch_bootstrap_static().await?;

    let team_map = create_team_short_name_map(&data.teams);
    let target_team_ids = if let Some(ref team_name) = args.team {
        find_team_ids_by_name(&data.teams, team_name)
    } else {
        Vec::new()
    };

    let target_region_id = if let Some(ref region_query) = args.region {
        find_region_id(region_query)
    } else {
        None
    };

    let mut players = filter_players(data.elements, &args, &target_team_ids, target_region_id);
    sort_players(&mut players, &args.sort);

    print_players(&players, &args, &team_map);

    Ok(())
}

fn filter_players(
    players: Vec<Element>,
    args: &PlayerFilterArgs,
    target_team_ids: &[u64],
    target_region_id: Option<u64>,
) -> Vec<Element> {
    players
        .into_iter()
        .filter(|player| {
            let position_match = if let Some(ref pos) = args.position {
                player.element_type == pos.element_type_id() as u64
            } else {
                true
            };
            let team_match = if args.team.is_some() {
                target_team_ids.contains(&player.team)
            } else {
                true
            };
            let name_match = if let Some(ref n) = args.name {
                let normalized_player_name = deunicode(&player.web_name).to_lowercase();
                let normalized_query = deunicode(n).to_lowercase();
                normalized_player_name.contains(&normalized_query)
            } else {
                true
            };
            let region_match = if args.region.is_some() {
                if let Some(r) = target_region_id {
                    player.region == Some(r)
                } else {
                    false
                }
            } else {
                true
            };
            let cost_match = {
                let p_cost = player.now_cost as f64;
                let min_match = if let Some(min) = args.min_cost {
                    p_cost >= min * 10.0
                } else {
                    true
                };
                let max_match = if let Some(max) = args.max_cost {
                    p_cost <= max * 10.0
                } else {
                    true
                };
                min_match && max_match
            };
            let available_match = if args.available {
                player
                    .status
                    .is_available(player.chance_of_playing_next_round)
            } else {
                true
            };
            let sel_match = if let Some(max_sel) = args.max_sel {
                player.selected_by_percent <= max_sel
            } else {
                true
            };
            position_match
                && team_match
                && name_match
                && region_match
                && cost_match
                && available_match
                && sel_match
        })
        .collect()
}

fn sort_players(players: &mut [Element], sort_by: &SortBy) {
    players.sort_by(|a, b| sort_by.value(b).total_cmp(&sort_by.value(a)));
}

fn print_players(players: &[Element], args: &PlayerFilterArgs, team_map: &HashMap<u64, String>) {
    let stat_label = args.sort.stat_label();

    if let Some(label) = stat_label {
        println!(
            "{:>id_w$}  {:<name_w$}  {:<pos_w$}  {:<team_w$}  {:>cost_w$}  {:>sel_w$}  {:>form_w$}  {:>pts_w$}  {:>avail_w$}  {:>stat_w$}",
            "ID",
            "Name",
            "Pos",
            "Team",
            "Cost",
            "Sel%",
            "Form",
            "Pts",
            "Avail",
            label,
            id_w = WIDTH_ID,
            name_w = WIDTH_NAME,
            pos_w = WIDTH_POS,
            team_w = WIDTH_TEAM_SHORT_NAME,
            cost_w = WIDTH_COST,
            sel_w = WIDTH_SEL,
            form_w = WIDTH_FORM,
            pts_w = WIDTH_PTS,
            avail_w = WIDTH_AVAIL,
            stat_w = WIDTH_STAT,
        );
    } else {
        println!(
            "{:>id_w$}  {:<name_w$}  {:<pos_w$}  {:<team_w$}  {:>cost_w$}  {:>sel_w$}  {:>form_w$}  {:>pts_w$}  {:>avail_w$}  {:<news_w$}",
            "ID",
            "Name",
            "Pos",
            "Team",
            "Cost",
            "Sel%",
            "Form",
            "Pts",
            "Avail",
            "News",
            id_w = WIDTH_ID,
            name_w = WIDTH_NAME,
            pos_w = WIDTH_POS,
            team_w = WIDTH_TEAM_SHORT_NAME,
            cost_w = WIDTH_COST,
            sel_w = WIDTH_SEL,
            form_w = WIDTH_FORM,
            pts_w = WIDTH_PTS,
            avail_w = WIDTH_AVAIL,
            news_w = WIDTH_NEWS,
        );
    }

    for player in players.iter().take(args.limit) {
        let team_name = team_map
            .get(&player.team)
            .map(|s| s.as_str())
            .unwrap_or("Unknown");

        let pos_name = Position::from_element_type_id(player.element_type)
            .map(|p| p.display_name())
            .unwrap_or("N/A");

        let cost = format!("{:.1}", player.now_cost as f64 / 10.0);
        let avail = format_chance_of_playing(player.chance_of_playing_next_round, &player.news);

        if stat_label.is_some() {
            let stat_value = args.sort.format_value(player);
            println!(
                "{:>id_w$}  {:<name_w$}  {:<pos_w$}  {:<team_w$}  {:>cost_w$}  {:>sel_w$.1}  {:>form_w$.1}  {:>pts_w$}  {}  {:>stat_w$}",
                player.id,
                truncate(&player.web_name, WIDTH_NAME),
                pos_name,
                truncate(team_name, WIDTH_TEAM_SHORT_NAME),
                cost,
                player.selected_by_percent,
                player.form,
                player.total_points,
                avail,
                stat_value,
                id_w = WIDTH_ID,
                name_w = WIDTH_NAME,
                pos_w = WIDTH_POS,
                team_w = WIDTH_TEAM_SHORT_NAME,
                cost_w = WIDTH_COST,
                sel_w = WIDTH_SEL,
                form_w = WIDTH_FORM,
                pts_w = WIDTH_PTS,
                stat_w = WIDTH_STAT,
            );
        } else {
            println!(
                "{:>id_w$}  {:<name_w$}  {:<pos_w$}  {:<team_w$}  {:>cost_w$}  {:>sel_w$.1}  {:>form_w$.1}  {:>pts_w$}  {}  {:<news_w$}",
                player.id,
                truncate(&player.web_name, WIDTH_NAME),
                pos_name,
                truncate(team_name, WIDTH_TEAM_SHORT_NAME),
                cost,
                player.selected_by_percent,
                player.form,
                player.total_points,
                avail,
                player.news,
                id_w = WIDTH_ID,
                name_w = WIDTH_NAME,
                pos_w = WIDTH_POS,
                team_w = WIDTH_TEAM_SHORT_NAME,
                cost_w = WIDTH_COST,
                sel_w = WIDTH_SEL,
                form_w = WIDTH_FORM,
                pts_w = WIDTH_PTS,
                news_w = WIDTH_NEWS,
            );
        }
    }
}
