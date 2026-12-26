pub const SIDE: usize = 640;
pub const HALF: [f64; 3] = [199.5, 126.0, 157.5];
pub const CAMERA: f64 = 2000.0;
/// How wide the pen is.
#[cfg(target_arch = "x86_64")]
pub const PEN: f64 = 1.56;

/// From one stroke of a row to the next.
pub const PITCH: f64 = 9.4;
/// How long the strokes are in front, on the silhouette and behind.
pub const TALL: [f64; 3] = [25.0, 18.0, 15.0];
/// Where a stroke bends, as a part of its length.
pub const KNEE: f64 = 0.65;
/// How much each half of a stroke leans with the edges that it follows, in front, on the silhouette and behind.
pub const LEAN: [[f64; 2]; 3] = [[1.45, 1.35], [1.45, 1.35], [1.35, 1.35]];
pub const SOFT: f64 = 0.29;
/// Which of two rows wins the corner where they meet, by the axis of its edge. The silhouette counts as one.
pub const RANK: [f64; 3] = [4.0, 5.5, 2.5];
/// How much of the line is one round corner.
pub const ROUND: f64 = 3.2;

/// Half of the width of a channel.
pub const WIDE: f64 = 10.0;
/// How far outside of the box the silhouette runs.
pub const HAIR: f64 = 6.0;
/// From the end of one channel to the end of the next.
pub const PLUG: f64 = 6.4;
/// How far from the corner nearest to the eye the channels end while all of them are closed.
pub const HUB: f64 = 12.5;
/// The farthest that they end from any corner.
pub const FARTHEST: f64 = 40.0;
/// From a stroke to what it must not touch.
pub const SLIP: f64 = 2.2;
/// How much closer than that its foot may stand to what it leans away from.
pub const FOOT: f64 = 4.0;
/// From a stroke to the end of its side before it starts to grow.
pub const WHITE: f64 = 1.0;
/// How much wider than the channel its opening is, on each side.
pub const LIP: f64 = 4.5;
/// From the strokes in front to the end of a channel behind them.
pub const OVER: f64 = 4.6;
/// From the wall of a channel in front to a channel behind that runs beside it.
pub const BESIDE: f64 = 12.0;
/// From a stroke that hangs to the other side of its row.
pub const TIP: f64 = 4.5;
/// How far a closing may lean.
pub const SLANT: f64 = 9.0;

/// How much longer a stroke gets when it has one more unit of room.
pub const STEEP: f64 = 6.0;
/// How much longer a channel gets when its face looks one unit thicker.
pub const GROW: f64 = 64.0;
/// How thick a face has to look for channels on it, for a channel to its third side, and for channels behind it.
pub const THIN: f64 = 14.0;
pub const SLID: f64 = 10.0;
pub const SUNK: f64 = 24.0;
pub const OPEN: f64 = 46.0;
/// How long before a channel opens the strokes begin to make room for it.
pub const ROOM: f64 = 32.0;
pub const EASE: f64 = 8.0;

pub const PAST: f64 = 60.0;
pub const AWAY: f64 = 80.0;
pub const FAR: f64 = 400.0;
/// The number of the last stroke that fits on the page.
pub const MOST: i32 = 49;

/// How thick the bars of the figure are and how far from the edge they begin next to an open gap, fitted to a drawing of Foust.
pub const BAR: f64 = 14.7;
pub const GAP: f64 = 19.2;
/// How thick a face looks when the gaps next to it are fully open.
pub const AJAR: f64 = 40.0;
/// Half of the least width of a channel.
pub const NARROW: f64 = 3.5;
/// How long the strokes on the silhouette may get, and over what they go on.
pub const LONG: f64 = 105.0;
pub const SPAN: f64 = 12.0;
