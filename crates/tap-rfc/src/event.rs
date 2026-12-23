#[derive(Debug, PartialEq, Clone)]
pub enum Event {
    RoomEnter(String),   // EVT ROOM PRESENCE ENTER <player_name>
    RoomLeave(String),   // EVT ROOM PRESENCE LEAVE <player_name>
    StatsPlayer(u32),    // EVT STATS players=<count>
    GroupInvite(String), // EVT GROUP INVITE <leader>
    GroupJoin(String),   // EVT GROUP JOIN <username>
    GroupLeave(String),  // EVT GROUP LEAVE <username>
    RoomChat { user: String, message: String },
    GlobalChat { user: String, message: String },
    GroupChat { user: String, message: String },
}
