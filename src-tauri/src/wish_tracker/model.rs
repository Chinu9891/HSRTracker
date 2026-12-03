use chrono::{DateTime, Utc};


pub enum TrackerMode {
    Single,
    Multi
}

pub enum TrackingState {
    SeekingItem,
    AwaitingSignal
}

pub struct WishItem {
    obtained_at: DateTime<Utc>,
       
}