use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use super::Element;

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum TeamSortBy {
    #[default]
    #[value(alias = "pos")]
    Position,
    #[value(alias = "str")]
    Strength,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum TeamFormSortBy {
    #[default]
    #[value(alias = "total")]
    Total,
    #[value(alias = "fwd")]
    Forward,
    #[value(alias = "mid")]
    Midfielder,
    #[value(alias = "def")]
    Defender,
    #[value(alias = "gkp", alias = "gk")]
    Goalkeeper,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum TeamTrendSortBy {
    #[default]
    #[value(alias = "pts", alias = "points")]
    Pts,
    #[value(alias = "xg")]
    Xg,
    #[value(alias = "xgc")]
    Xgc,
    #[value(alias = "bps")]
    Bps,
    #[value(alias = "ict")]
    Ict,
    #[value(alias = "saves")]
    Saves,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum BuySortBy {
    #[default]
    Form,
    #[value(alias = "xgi90")]
    Xgi,
    Fdr,
    #[value(alias = "points")]
    Pts,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum SortBy {
    Cost,
    SelectedBy,
    Form,
    #[value(alias = "minutes-played")]
    Minutes,
    #[value(alias = "goals")]
    GoalsScored,
    #[value(alias = "assists")]
    Assists,
    #[value(alias = "clean-sheets")]
    CleanSheets,
    #[value(alias = "goals-conceded")]
    GoalsConceded,
    #[value(alias = "own-goals")]
    OwnGoals,
    #[value(alias = "penalties-saved")]
    PenaltiesSaved,
    #[value(alias = "penalties-missed")]
    PenaltiesMissed,
    #[value(alias = "yellow-cards")]
    YellowCards,
    #[value(alias = "red-cards")]
    RedCards,
    #[value(alias = "saves")]
    Saves,
    #[value(alias = "bonus")]
    Bonus,
    #[value(alias = "bps")]
    Bps,
    #[value(alias = "influence")]
    Influence,
    #[value(alias = "creativity")]
    Creativity,
    #[value(alias = "threat")]
    Threat,
    #[value(alias = "ict-index")]
    IctIndex,
    #[value(alias = "dream-team")]
    DreamTeamCount,
    #[value(alias = "value-form")]
    ValueForm,
    #[value(alias = "value-season")]
    ValueSeason,
    #[value(alias = "points-per-game")]
    PointsPerGame,
    #[value(alias = "xg")]
    ExpectedGoals,
    #[value(alias = "xa")]
    ExpectedAssists,
    #[value(alias = "xgi")]
    ExpectedGoalInvolvements,
    #[value(alias = "xgc")]
    ExpectedGoalsConceded,
    #[value(alias = "starts")]
    Starts,
    #[value(alias = "tackles")]
    Tackles,
    #[value(alias = "cbi")]
    ClearancesBlocksInterceptions,
    #[value(alias = "recoveries")]
    Recoveries,
    #[value(alias = "defensive-contribution")]
    DefensiveContribution,
    #[value(alias = "ti")]
    TransfersIn,
    #[value(alias = "to")]
    TransfersOut,
    #[value(alias = "tie")]
    TransfersInEvent,
    #[value(alias = "toe")]
    TransfersOutEvent,
    #[value(alias = "pre", alias = "price-rise-event")]
    PriceRiseEvent,
    #[value(alias = "prs", alias = "price-rise-start")]
    PriceRiseStart,
    #[default]
    Points,
}

impl SortBy {
    /// Value of this metric for a player, used both for sorting (descending)
    /// and for the stat column. Prices are converted from tenths to millions.
    pub fn value(&self, p: &Element) -> f64 {
        match self {
            SortBy::Assists => p.assists as f64,
            SortBy::Bonus => p.bonus as f64,
            SortBy::Bps => p.bps as f64,
            SortBy::CleanSheets => p.clean_sheets as f64,
            SortBy::ClearancesBlocksInterceptions => p.clearances_blocks_interceptions as f64,
            SortBy::Cost => p.now_cost as f64 / 10.0,
            SortBy::Creativity => p.creativity,
            SortBy::DefensiveContribution => p.defensive_contribution as f64,
            SortBy::DreamTeamCount => p.dreamteam_count as f64,
            SortBy::ExpectedAssists => p.expected_assists,
            SortBy::ExpectedGoalInvolvements => p.expected_goal_involvements,
            SortBy::ExpectedGoals => p.expected_goals,
            SortBy::ExpectedGoalsConceded => p.expected_goals_conceded,
            SortBy::Form => p.form,
            SortBy::GoalsConceded => p.goals_conceded as f64,
            SortBy::GoalsScored => p.goals_scored as f64,
            SortBy::IctIndex => p.ict_index,
            SortBy::Influence => p.influence,
            SortBy::Minutes => p.minutes as f64,
            SortBy::OwnGoals => p.own_goals as f64,
            SortBy::PenaltiesMissed => p.penalties_missed as f64,
            SortBy::PenaltiesSaved => p.penalties_saved as f64,
            SortBy::Points => p.total_points as f64,
            SortBy::PointsPerGame => p.points_per_game,
            SortBy::PriceRiseEvent => p.cost_change_event as f64 / 10.0,
            SortBy::PriceRiseStart => p.cost_change_start as f64 / 10.0,
            SortBy::Recoveries => p.recoveries as f64,
            SortBy::RedCards => p.red_cards as f64,
            SortBy::Saves => p.saves as f64,
            SortBy::SelectedBy => p.selected_by_percent,
            SortBy::Starts => p.starts as f64,
            SortBy::Tackles => p.tackles as f64,
            SortBy::Threat => p.threat,
            SortBy::TransfersIn => p.transfers_in as f64,
            SortBy::TransfersInEvent => p.transfers_in_event as f64,
            SortBy::TransfersOut => p.transfers_out as f64,
            SortBy::TransfersOutEvent => p.transfers_out_event as f64,
            SortBy::ValueForm => p.value_form,
            SortBy::ValueSeason => p.value_season,
            SortBy::YellowCards => p.yellow_cards as f64,
        }
    }

    /// Decimal places used when showing `value` (0 for counts)
    pub fn precision(&self) -> usize {
        match self {
            SortBy::ExpectedAssists
            | SortBy::ExpectedGoalInvolvements
            | SortBy::ExpectedGoals
            | SortBy::ExpectedGoalsConceded => 2,
            SortBy::Cost
            | SortBy::Creativity
            | SortBy::Form
            | SortBy::IctIndex
            | SortBy::Influence
            | SortBy::PointsPerGame
            | SortBy::PriceRiseEvent
            | SortBy::PriceRiseStart
            | SortBy::SelectedBy
            | SortBy::Threat
            | SortBy::ValueForm
            | SortBy::ValueSeason => 1,
            _ => 0,
        }
    }

    /// `value` formatted with `precision` decimal places
    pub fn format_value(&self, p: &Element) -> String {
        format!("{:.*}", self.precision(), self.value(p))
    }

    pub fn stat_label(&self) -> Option<&'static str> {
        match self {
            SortBy::Minutes => Some("MP"),
            SortBy::GoalsScored => Some("G"),
            SortBy::Assists => Some("A"),
            SortBy::CleanSheets => Some("CS"),
            SortBy::GoalsConceded => Some("GC"),
            SortBy::OwnGoals => Some("OG"),
            SortBy::PenaltiesSaved => Some("PS"),
            SortBy::PenaltiesMissed => Some("PM"),
            SortBy::YellowCards => Some("YC"),
            SortBy::RedCards => Some("RC"),
            SortBy::Saves => Some("S"),
            SortBy::Bonus => Some("B"),
            SortBy::Bps => Some("BPS"),
            SortBy::Influence => Some("INF"),
            SortBy::Creativity => Some("CRE"),
            SortBy::Threat => Some("THR"),
            SortBy::IctIndex => Some("ICT"),
            SortBy::DreamTeamCount => Some("DT"),
            SortBy::ValueForm => Some("V-F"),
            SortBy::ValueSeason => Some("V-S"),
            SortBy::PointsPerGame => Some("PPG"),
            SortBy::ExpectedGoals => Some("xG"),
            SortBy::ExpectedAssists => Some("xA"),
            SortBy::ExpectedGoalInvolvements => Some("xGI"),
            SortBy::ExpectedGoalsConceded => Some("xGC"),
            SortBy::Starts => Some("STR"),
            SortBy::Tackles => Some("TCK"),
            SortBy::ClearancesBlocksInterceptions => Some("CBI"),
            SortBy::Recoveries => Some("REC"),
            SortBy::DefensiveContribution => Some("DEF"),
            SortBy::TransfersIn => Some("TI"),
            SortBy::TransfersOut => Some("TO"),
            SortBy::TransfersInEvent => Some("TIE"),
            SortBy::TransfersOutEvent => Some("TOE"),
            SortBy::PriceRiseEvent => Some("CCE"),
            SortBy::PriceRiseStart => Some("CCS"),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, std::hash::Hash, Serialize, Deserialize)]
pub enum PlayerStatus {
    #[serde(rename = "a")]
    Available,
    #[serde(rename = "d")]
    Doubtful,
    #[serde(rename = "i")]
    Injured,
    #[serde(rename = "s")]
    Suspended,
    #[serde(rename = "u")]
    Unavailable,
    #[serde(rename = "n")]
    NotAvailable,
    #[serde(other)]
    Unknown,
}

impl PlayerStatus {
    pub fn is_available(&self, chance: Option<u64>) -> bool {
        match self {
            Self::Available => true,
            _ => chance == Some(100),
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Available => "Available",
            Self::Doubtful => "Doubtful",
            Self::Injured => "Injured",
            Self::Suspended => "Suspended",
            Self::Unavailable => "Unavailable",
            Self::NotAvailable => "Not Available",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Debug, ValueEnum)]
pub enum Position {
    #[value(alias = "gkp", alias = "gk")]
    Goalkeeper,
    #[value(alias = "def", alias = "df")]
    Defender,
    #[value(alias = "mid", alias = "mf")]
    Midfielder,
    #[value(alias = "fwd", alias = "fw")]
    Forward,
}

impl Position {
    pub fn element_type_id(&self) -> u8 {
        match self {
            Position::Goalkeeper => 1,
            Position::Defender => 2,
            Position::Midfielder => 3,
            Position::Forward => 4,
        }
    }
    pub fn display_name(&self) -> &'static str {
        match self {
            Position::Goalkeeper => "GKP",
            Position::Defender => "DEF",
            Position::Midfielder => "MID",
            Position::Forward => "FWD",
        }
    }
    pub fn from_element_type_id(id: u64) -> Option<Self> {
        match id {
            1 => Some(Position::Goalkeeper),
            2 => Some(Position::Defender),
            3 => Some(Position::Midfielder),
            4 => Some(Position::Forward),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum XgSortBy {
    #[value(alias = "goals")]
    Goals,
    #[default]
    #[value(alias = "xg")]
    Xg,
    #[value(alias = "diff")]
    Diff,
    #[value(alias = "ratio")]
    Ratio,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum XaSortBy {
    #[value(alias = "assists")]
    Assists,
    #[default]
    #[value(alias = "xa")]
    Xa,
    #[value(alias = "diff")]
    Diff,
    #[value(alias = "ratio")]
    Ratio,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum XgiSortBy {
    #[value(alias = "actual")]
    Actual,
    #[default]
    #[value(alias = "xgi")]
    Xgi,
    #[value(alias = "diff")]
    Diff,
    #[value(alias = "ratio")]
    Ratio,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum XgcSortBy {
    #[value(alias = "goals")]
    Goals,
    #[default]
    #[value(alias = "xgc")]
    Xgc,
    #[value(alias = "diff")]
    Diff,
    #[value(alias = "ratio")]
    Ratio,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum TeamHaSortBy {
    #[value(alias = "pts")]
    Pts,
    #[default]
    #[value(alias = "hpts")]
    HomePts,
    #[value(alias = "apts")]
    AwayPts,
    #[value(alias = "diff")]
    Diff,
}

#[derive(Clone, Debug, PartialEq, ValueEnum)]
pub enum SetPieceType {
    #[value(alias = "corners")]
    Corner,
    #[value(alias = "freekick", alias = "free-kick", alias = "direct-freekick")]
    Fk,
    #[value(alias = "penalty", alias = "penalties")]
    Pen,
}

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum TeamStatsSortBy {
    #[value(alias = "cs")]
    Cs,
    #[value(alias = "ga")]
    Ga,
    #[value(alias = "gf")]
    Gf,
    #[default]
    #[value(alias = "xg")]
    Xg,
    #[value(alias = "xga")]
    Xga,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_by_precision() {
        assert_eq!(SortBy::ExpectedGoals.precision(), 2);
        assert_eq!(SortBy::Form.precision(), 1);
        assert_eq!(SortBy::PriceRiseEvent.precision(), 1);
        assert_eq!(SortBy::GoalsScored.precision(), 0);
        assert_eq!(SortBy::TransfersIn.precision(), 0);
    }

    #[test]
    fn test_position_element_type_id() {
        assert_eq!(Position::Goalkeeper.element_type_id(), 1);
        assert_eq!(Position::Defender.element_type_id(), 2);
        assert_eq!(Position::Midfielder.element_type_id(), 3);
        assert_eq!(Position::Forward.element_type_id(), 4);
    }
}
