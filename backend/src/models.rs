use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BoardPhase {
    SafetyCheck,
    Brainstorm,
    Grouping,
    Voting,
    ActionItems,
    Archived,
}

impl BoardPhase {
    pub fn as_str(&self) -> &'static str {
        match self {
            BoardPhase::SafetyCheck => "SAFETY_CHECK",
            BoardPhase::Brainstorm => "BRAINSTORM",
            BoardPhase::Grouping => "GROUPING",
            BoardPhase::Voting => "VOTING",
            BoardPhase::ActionItems => "ACTION_ITEMS",
            BoardPhase::Archived => "ARCHIVED",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "SAFETY_CHECK" => Some(BoardPhase::SafetyCheck),
            "BRAINSTORM" => Some(BoardPhase::Brainstorm),
            "GROUPING" => Some(BoardPhase::Grouping),
            "VOTING" => Some(BoardPhase::Voting),
            "ACTION_ITEMS" => Some(BoardPhase::ActionItems),
            "ARCHIVED" => Some(BoardPhase::Archived),
            _ => None,
        }
    }

    pub fn next_phase(&self) -> Option<Self> {
        match self {
            BoardPhase::SafetyCheck => Some(BoardPhase::Brainstorm),
            BoardPhase::Brainstorm => Some(BoardPhase::Grouping),
            BoardPhase::Grouping => Some(BoardPhase::Voting),
            BoardPhase::Voting => Some(BoardPhase::ActionItems),
            BoardPhase::ActionItems => Some(BoardPhase::Archived),
            BoardPhase::Archived => None,
        }
    }

    pub fn previous_phase(&self) -> Option<Self> {
        match self {
            BoardPhase::SafetyCheck => None,
            BoardPhase::Brainstorm => Some(BoardPhase::SafetyCheck),
            BoardPhase::Grouping => Some(BoardPhase::Brainstorm),
            BoardPhase::Voting => Some(BoardPhase::Grouping),
            BoardPhase::ActionItems => Some(BoardPhase::Voting),
            BoardPhase::Archived => Some(BoardPhase::ActionItems),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub title: String,
    pub phase: BoardPhase,
    #[serde(skip_serializing, default)]
    pub facilitator_token: String,
    pub max_votes_per_user: i32,
    pub timer_seconds_remaining: i32,
    pub timer_is_running: bool,
    pub timer_ends_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub id: String,
    pub board_id: String,
    pub title: String,
    pub color: String,
    pub order_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardReaction {
    pub emoji: String,
    pub count: i32,
    #[serde(default)]
    pub users: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub column_id: String,
    pub board_id: String,
    pub content: String,
    pub author_session_hash: String,
    pub parent_card_id: Option<String>,
    pub is_masked: bool,
    pub is_ai_generated: bool,
    pub vote_count: i32,
    #[serde(default)]
    pub reactions: Vec<CardReaction>,
    pub created_at: i64,
}

/// Durante a fase VOTING o total de votos por card fica oculto para todos:
/// cada participante só conhece os próprios votos (user_voted_card_ids).
/// Os totais voltam a ser enviados quando a fase avança.
pub fn hide_vote_counts_during_voting(phase: BoardPhase, cards: &mut [Card]) {
    if phase == BoardPhase::Voting {
        for card in cards {
            card.vote_count = 0;
        }
    }
}

#[cfg(test)]
mod hide_votes_tests {
    use super::*;

    fn card_with_votes(votes: i32) -> Card {
        Card {
            id: "c1".into(),
            column_id: "col".into(),
            board_id: "b".into(),
            content: "x".into(),
            author_session_hash: "h".into(),
            parent_card_id: None,
            is_masked: false,
            is_ai_generated: false,
            vote_count: votes,
            reactions: vec![],
            created_at: 0,
        }
    }

    #[test]
    fn zera_totais_na_votacao() {
        let mut cards = vec![card_with_votes(3), card_with_votes(1)];
        hide_vote_counts_during_voting(BoardPhase::Voting, &mut cards);
        assert!(cards.iter().all(|c| c.vote_count == 0));
    }

    #[test]
    fn mantem_totais_fora_da_votacao() {
        for phase in [BoardPhase::Grouping, BoardPhase::ActionItems, BoardPhase::Archived] {
            let mut cards = vec![card_with_votes(3)];
            hide_vote_counts_during_voting(phase, &mut cards);
            assert_eq!(cards[0].vote_count, 3);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionItem {
    pub id: String,
    pub board_id: String,
    pub description: String,
    pub owner: Option<String>,
    pub is_ai_generated: bool,
    pub status: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyCheckSummary {
    pub count: i32,
    pub average: f64,
    pub distribution: [i32; 5], // index 0 = score 1, index 4 = score 5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardStateSnapshot {
    pub board: Board,
    pub columns: Vec<Column>,
    pub cards: Vec<Card>,
    pub action_items: Vec<ActionItem>,
    pub safety_summary: Option<SafetyCheckSummary>,
    pub user_voted_card_ids: Vec<String>,
    pub is_facilitator: bool,
    pub session_hash: String,
    #[serde(default)]
    pub online_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsMessage {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub payload: serde_json::Value,
    #[serde(default)]
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBoardRequest {
    pub title: String,
    #[serde(default)]
    pub max_votes_per_user: Option<i32>,
    #[serde(default)]
    pub columns: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBoardResponse {
    pub id: String,
    pub title: String,
    pub facilitator_token: String,
    pub invite_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminMetrics {
    pub total_boards: usize,
    pub active_boards_30d: usize,
    pub total_cards: usize,
    pub total_votes: usize,
    pub total_action_items: usize,
    pub db_size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminBoardSummary {
    pub id: String,
    pub title: String,
    pub phase: String,
    pub card_count: usize,
    pub action_count: usize,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminMetricsResponse {
    pub metrics: AdminMetrics,
    pub active_boards_memory: usize,
    pub boards: Vec<AdminBoardSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminPurgeResponse {
    pub purged_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminDeleteResponse {
    pub deleted: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_board_serialization_does_not_leak_facilitator_token() {
        let board = Board {
            id: "01HGW".to_string(),
            title: "Test Board".to_string(),
            phase: BoardPhase::SafetyCheck,
            facilitator_token: "secret_token_123".to_string(),
            max_votes_per_user: 5,
            timer_seconds_remaining: 300,
            timer_is_running: false,
            timer_ends_at: None,
            created_at: 1000,
        };

        let serialized = serde_json::to_string(&board).expect("failed to serialize board");
        assert!(
            !serialized.contains("secret_token_123"),
            "facilitator_token value was leaked in serialized JSON: {}",
            serialized
        );
        assert!(
            !serialized.contains("facilitator_token"),
            "facilitator_token key was leaked in serialized JSON: {}",
            serialized
        );

        let val: serde_json::Value = serde_json::from_str(&serialized).expect("failed to deserialize");
        assert!(val.get("facilitator_token").is_none());
    }

    #[test]
    fn test_board_state_snapshot_does_not_leak_facilitator_token() {
        let board = Board {
            id: "01HGW".to_string(),
            title: "Test Board".to_string(),
            phase: BoardPhase::SafetyCheck,
            facilitator_token: "secret_token_123".to_string(),
            max_votes_per_user: 5,
            timer_seconds_remaining: 300,
            timer_is_running: false,
            timer_ends_at: None,
            created_at: 1000,
        };

        let snapshot = BoardStateSnapshot {
            board,
            columns: vec![],
            cards: vec![],
            action_items: vec![],
            safety_summary: None,
            user_voted_card_ids: vec![],
            is_facilitator: false,
            session_hash: "sess_hash".to_string(),
            online_count: 1,
        };

        let serialized = serde_json::to_string(&snapshot).expect("failed to serialize snapshot");
        assert!(
            !serialized.contains("secret_token_123"),
            "facilitator_token value was leaked in snapshot JSON: {}",
            serialized
        );
        assert!(
            !serialized.contains("facilitator_token"),
            "facilitator_token key was leaked in snapshot JSON: {}",
            serialized
        );
    }
}

