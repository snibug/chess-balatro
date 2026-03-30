use bevy::prelude::*;
use crate::game::PieceType;

/// Piece texture handles loaded from asset files
#[derive(Resource)]
pub struct PieceTextures {
    pub friendly: [Handle<Image>; 5], // Pawn, Knight, Bishop, Rook, Queen
    pub enemy: [Handle<Image>; 5],
}

const ASSET_BASE: &str = "pieces";

pub fn setup_piece_textures(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    // Friendly = White pieces, Enemy = Black pieces
    let friendly = [
        asset_server.load(format!("{}/W_Pawn.png", ASSET_BASE)),
        asset_server.load(format!("{}/W_Knight.png", ASSET_BASE)),
        asset_server.load(format!("{}/W_Bishop.png", ASSET_BASE)),
        asset_server.load(format!("{}/W_Rook.png", ASSET_BASE)),
        asset_server.load(format!("{}/W_Queen.png", ASSET_BASE)),
    ];

    let enemy = [
        asset_server.load(format!("{}/B_Pawn.png", ASSET_BASE)),
        asset_server.load(format!("{}/B_Knight.png", ASSET_BASE)),
        asset_server.load(format!("{}/B_Bishop.png", ASSET_BASE)),
        asset_server.load(format!("{}/B_Rook.png", ASSET_BASE)),
        asset_server.load(format!("{}/B_Queen.png", ASSET_BASE)),
    ];

    commands.insert_resource(PieceTextures { friendly, enemy });
}

pub fn piece_type_index(piece: PieceType) -> usize {
    match piece {
        PieceType::Pawn => 0,
        PieceType::Knight => 1,
        PieceType::Bishop => 2,
        PieceType::Rook => 3,
        PieceType::Queen => 4,
    }
}
