#[cfg(test)]
mod tests {
    use crate::game::*;

    fn empty_board() -> BoardState {
        BoardState::default()
    }

    // =============================================
    // calculate_enemy_captures tests
    // =============================================

    #[test]
    fn enemy_rook_captures_friendly_in_line() {
        let mut board = empty_board();
        // Enemy rook at (2,2), friendly pawn at (2,4)
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(2, 4), Some(TileContent::Friendly(PieceType::Pawn)));

        let captures = board.calculate_enemy_captures(BoardPos::new(2, 2), PieceType::Rook);
        assert!(!captures.is_empty(), "Rook should capture pawn in same column");
        assert_eq!(captures[0].0, BoardPos::new(2, 4));
    }

    #[test]
    fn enemy_rook_blocked_by_own_piece() {
        let mut board = empty_board();
        // Enemy rook at (2,2), another enemy at (2,3), friendly at (2,4)
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(2, 3), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(2, 4), Some(TileContent::Friendly(PieceType::Pawn)));

        let captures = board.calculate_enemy_captures(BoardPos::new(2, 2), PieceType::Rook);
        assert!(captures.is_empty(), "Rook should be blocked by own piece");
    }

    #[test]
    fn enemy_bishop_captures_diagonal() {
        let mut board = empty_board();
        board.set(BoardPos::new(0, 0), Some(TileContent::Enemy(PieceType::Bishop)));
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Queen)));

        let captures = board.calculate_enemy_captures(BoardPos::new(0, 0), PieceType::Bishop);
        assert!(!captures.is_empty(), "Bishop should capture queen on diagonal");
        assert_eq!(captures[0].0, BoardPos::new(2, 2));
    }

    #[test]
    fn enemy_knight_captures_l_shape() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Knight)));
        board.set(BoardPos::new(3, 4), Some(TileContent::Friendly(PieceType::Rook)));

        let captures = board.calculate_enemy_captures(BoardPos::new(2, 2), PieceType::Knight);
        assert!(!captures.is_empty(), "Knight should capture rook at L-shape");
        assert!(captures.iter().any(|(p, _)| *p == BoardPos::new(3, 4)));
    }

    #[test]
    fn enemy_pawn_captures_downward_diagonal() {
        let mut board = empty_board();
        // Enemy pawn at (2,3), friendly at (1,2) and (3,2)
        board.set(BoardPos::new(2, 3), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(1, 2), Some(TileContent::Friendly(PieceType::Pawn)));
        board.set(BoardPos::new(3, 2), Some(TileContent::Friendly(PieceType::Bishop)));

        let captures = board.calculate_enemy_captures(BoardPos::new(2, 3), PieceType::Pawn);
        assert_eq!(captures.len(), 2, "Pawn should capture both diagonals downward");
    }

    #[test]
    fn enemy_pawn_does_not_capture_forward() {
        let mut board = empty_board();
        // Enemy pawn at (2,3), friendly directly below at (2,2)
        board.set(BoardPos::new(2, 3), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Pawn)));

        let captures = board.calculate_enemy_captures(BoardPos::new(2, 3), PieceType::Pawn);
        assert!(captures.is_empty(), "Pawn should NOT capture straight forward");
    }

    #[test]
    fn enemy_queen_captures_all_directions() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Queen)));
        // Friendlies in multiple directions
        board.set(BoardPos::new(2, 4), Some(TileContent::Friendly(PieceType::Pawn))); // up
        board.set(BoardPos::new(4, 4), Some(TileContent::Friendly(PieceType::Pawn))); // diagonal
        board.set(BoardPos::new(0, 2), Some(TileContent::Friendly(PieceType::Pawn))); // left

        let captures = board.calculate_enemy_captures(BoardPos::new(2, 2), PieceType::Queen);
        assert_eq!(captures.len(), 3, "Queen should capture in 3 directions");
    }

    // =============================================
    // enemy_valid_moves tests
    // =============================================

    #[test]
    fn rook_valid_moves_from_center() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Rook)));

        let moves = board.enemy_valid_moves(BoardPos::new(2, 2), PieceType::Rook);
        // Rook moves 1 step in 4 directions: up, down, left, right
        assert_eq!(moves.len(), 4);
    }

    #[test]
    fn rook_blocked_by_board_edge() {
        let mut board = empty_board();
        board.set(BoardPos::new(0, 0), Some(TileContent::Enemy(PieceType::Rook)));

        let moves = board.enemy_valid_moves(BoardPos::new(0, 0), PieceType::Rook);
        // Corner: only up and right
        assert_eq!(moves.len(), 2);
    }

    #[test]
    fn pawn_moves_downward() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 3), Some(TileContent::Enemy(PieceType::Pawn)));

        let moves = board.enemy_valid_moves(BoardPos::new(2, 3), PieceType::Pawn);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0], BoardPos::new(2, 2), "Enemy pawn should move down");
    }

    #[test]
    fn pawn_blocked() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 1), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(2, 0), Some(TileContent::Friendly(PieceType::Pawn)));

        let moves = board.enemy_valid_moves(BoardPos::new(2, 1), PieceType::Pawn);
        assert!(moves.is_empty(), "Pawn should be blocked");
    }

    // =============================================
    // execute_enemy_turn tests (AI behavior)
    // =============================================

    #[test]
    fn ai_captures_when_possible() {
        let mut board = empty_board();
        // Enemy rook at (0,0), friendly pawn at (0,2) — rook can capture
        board.set(BoardPos::new(0, 0), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(0, 2), Some(TileContent::Friendly(PieceType::Pawn)));

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some(), "AI should make a move");
        let (from, to, captured) = result.unwrap();
        assert_eq!(from, BoardPos::new(0, 0));
        assert_eq!(to, BoardPos::new(0, 2), "AI should move to capture the pawn");
        assert!(captured.is_some(), "Should have captured");
        assert_eq!(captured.unwrap(), PieceType::Pawn);
    }

    #[test]
    fn ai_prefers_capturing_queen_over_pawn() {
        let mut board = empty_board();
        // Enemy queen at (2,2), friendly pawn at (2,4), friendly queen at (4,4)
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Queen)));
        board.set(BoardPos::new(2, 4), Some(TileContent::Friendly(PieceType::Pawn)));  // straight up
        board.set(BoardPos::new(4, 4), Some(TileContent::Friendly(PieceType::Queen))); // diagonal

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some());
        let (_from, to, captured) = result.unwrap();
        assert_eq!(to, BoardPos::new(4, 4), "AI should prefer capturing the queen (higher value)");
        assert_eq!(captured.unwrap(), PieceType::Queen);
    }

    #[test]
    fn ai_moves_toward_friendly_when_no_capture() {
        let mut board = empty_board();
        // Enemy rook at (0,0), friendly pawn far at (4,4)
        board.set(BoardPos::new(0, 0), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(4, 4), Some(TileContent::Friendly(PieceType::Pawn)));

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some());
        let (from, to, captured) = result.unwrap();
        assert_eq!(from, BoardPos::new(0, 0));
        assert!(captured.is_none());
        // Should move closer to (4,4) — either right (1,0) or up (0,1)
        let dist_before = 4 + 4; // manhattan from (0,0) to (4,4)
        let dist_after = (to.col - 4).abs() + (to.row - 4).abs();
        assert!(dist_after < dist_before, "AI should move closer to friendly piece, moved to {:?}", to);
    }

    #[test]
    fn ai_round_robin_across_enemies() {
        let mut board = empty_board();
        // Use rooks so they can move in any direction
        board.set(BoardPos::new(0, 4), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(4, 0), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Queen)));

        let mut turn_index = EnemyTurnIndex::default();

        let r1 = execute_enemy_turn(&mut board, &mut turn_index, 1);
        assert!(r1.is_some(), "First enemy should move");

        let r2 = execute_enemy_turn(&mut board, &mut turn_index, 1);
        assert!(r2.is_some(), "Second enemy should move");
    }

    #[test]
    fn ai_bishop_captures_diagonal_target() {
        let mut board = empty_board();
        // Enemy bishop at (0,0), friendly at (2,2) — should capture diagonally
        board.set(BoardPos::new(0, 0), Some(TileContent::Enemy(PieceType::Bishop)));
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Pawn)));

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some());
        let (_from, to, captured) = result.unwrap();
        assert_eq!(to, BoardPos::new(2, 2), "Bishop should capture diagonally");
        assert_eq!(captured.unwrap(), PieceType::Pawn);
    }

    #[test]
    fn ai_pawn_captures_adjacent_diagonal() {
        let mut board = empty_board();
        // Enemy pawn at (2,3), friendly at (1,2) — diagonal downward capture
        board.set(BoardPos::new(2, 3), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(1, 2), Some(TileContent::Friendly(PieceType::Rook)));

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some());
        let (_from, to, captured) = result.unwrap();
        assert_eq!(to, BoardPos::new(1, 2), "Pawn should capture diagonally downward");
        assert!(captured.is_some());
    }

    #[test]
    fn ai_knight_captures_over_blockers() {
        let mut board = empty_board();
        // Enemy knight at (2,2), surrounded by enemies, but can jump to capture at (3,4)
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Knight)));
        board.set(BoardPos::new(2, 3), Some(TileContent::Enemy(PieceType::Pawn))); // blocker
        board.set(BoardPos::new(3, 3), Some(TileContent::Enemy(PieceType::Pawn))); // blocker
        board.set(BoardPos::new(3, 4), Some(TileContent::Friendly(PieceType::Queen)));

        let mut turn_index = EnemyTurnIndex::default();
        // Skip the pawns (index 0, 1), get to the knight
        // Actually enemy_positions returns all enemies, knight might not be index 0
        // Let's find the knight and test directly
        let captures = board.calculate_enemy_captures(BoardPos::new(2, 2), PieceType::Knight);
        assert!(!captures.is_empty(), "Knight should be able to capture queen by jumping");
        assert!(captures.iter().any(|(p, _)| *p == BoardPos::new(3, 4)));
    }

    #[test]
    fn ai_avoids_danger_when_no_capture() {
        let mut board = empty_board();
        // Enemy rook at (2,0). Friendly rook at (0,2) covers column 0 and row 2.
        // Moving to (2,1) is safe, moving to (0,0) would put it in friendly rook's line.
        board.set(BoardPos::new(2, 0), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(0, 2), Some(TileContent::Friendly(PieceType::Rook)));

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some());
        let (_from, to, _) = result.unwrap();
        // Should prefer (2,1) over dangerous moves toward the friendly rook's line
        // At minimum, should not move to (0,0) or (1,0) which are in rook's range
        assert_ne!(to, BoardPos::new(0, 0), "Should avoid friendly rook's attack line");
    }

    #[test]
    fn ai_captures_adjacent_piece_immediately() {
        let mut board = empty_board();
        // Enemy queen at (2,2), friendly pawn RIGHT NEXT to it at (3,2)
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Queen)));
        board.set(BoardPos::new(3, 2), Some(TileContent::Friendly(PieceType::Pawn)));

        let mut turn_index = EnemyTurnIndex::default();
        let result = execute_enemy_turn(&mut board, &mut turn_index, 1);

        assert!(result.is_some());
        let (_from, to, captured) = result.unwrap();
        assert_eq!(to, BoardPos::new(3, 2), "Queen should capture adjacent pawn immediately");
        assert!(captured.is_some());
    }

    // =============================================
    // Player capture (calculate_captures) tests
    // =============================================

    #[test]
    fn player_captures_closest_enemy_only() {
        let mut board = empty_board();
        // Friendly bishop placed at (0,0), enemies at (1,1) and (2,2)
        board.set(BoardPos::new(0, 0), Some(TileContent::Friendly(PieceType::Bishop)));
        board.set(BoardPos::new(1, 1), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(2, 2), Some(TileContent::Enemy(PieceType::Rook)));

        let captures = board.calculate_captures(BoardPos::new(0, 0), PieceType::Bishop);
        assert_eq!(captures.len(), 1, "Should only capture closest enemy");
        assert_eq!(captures[0].0, BoardPos::new(1, 1), "Should capture the closer one");
    }

    #[test]
    fn player_queen_captures_one_only() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Queen)));
        // Enemies in multiple directions
        board.set(BoardPos::new(2, 4), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(4, 2), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(0, 0), Some(TileContent::Enemy(PieceType::Pawn)));

        let captures = board.calculate_captures(BoardPos::new(2, 2), PieceType::Queen);
        assert_eq!(captures.len(), 1, "Should capture only the single closest enemy");
    }

    #[test]
    fn player_knight_captures_at_l_shape() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Knight)));
        board.set(BoardPos::new(3, 4), Some(TileContent::Enemy(PieceType::Rook)));
        board.set(BoardPos::new(4, 3), Some(TileContent::Enemy(PieceType::Pawn)));

        let captures = board.calculate_captures(BoardPos::new(2, 2), PieceType::Knight);
        // Should only capture closest (both at distance 3 manhattan, so first found)
        assert_eq!(captures.len(), 1);
    }

    #[test]
    fn friendly_pieces_dont_block_capture() {
        let mut board = empty_board();
        // Rook at (0,0), friendly at (0,1), enemy at (0,2)
        board.set(BoardPos::new(0, 0), Some(TileContent::Friendly(PieceType::Rook)));
        board.set(BoardPos::new(0, 1), Some(TileContent::Friendly(PieceType::Pawn)));
        board.set(BoardPos::new(0, 2), Some(TileContent::Enemy(PieceType::Bishop)));

        let captures = board.calculate_captures(BoardPos::new(0, 0), PieceType::Rook);
        assert_eq!(captures.len(), 1, "Friendly piece should NOT block player capture");
        assert_eq!(captures[0].0, BoardPos::new(0, 2));
    }

    // =============================================
    // valid_moves_for_friendly tests
    // =============================================

    #[test]
    fn friendly_rook_moves_and_captures() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Rook)));
        board.set(BoardPos::new(2, 4), Some(TileContent::Enemy(PieceType::Pawn)));
        board.set(BoardPos::new(4, 2), Some(TileContent::Friendly(PieceType::Pawn))); // blocked

        let moves = board.valid_moves_for_friendly(BoardPos::new(2, 2), PieceType::Rook);
        // Up: (2,3) empty, (2,4) enemy = capturable
        assert!(moves.contains(&BoardPos::new(2, 3)));
        assert!(moves.contains(&BoardPos::new(2, 4)), "Should include capturable enemy square");
        // Right: (3,2) empty, (4,2) friendly = blocked
        assert!(moves.contains(&BoardPos::new(3, 2)));
        assert!(!moves.contains(&BoardPos::new(4, 2)), "Should NOT include friendly-occupied square");
    }

    #[test]
    fn friendly_pawn_moves_forward_captures_diagonal() {
        let mut board = empty_board();
        board.set(BoardPos::new(2, 2), Some(TileContent::Friendly(PieceType::Pawn)));
        board.set(BoardPos::new(1, 3), Some(TileContent::Enemy(PieceType::Rook)));

        let moves = board.valid_moves_for_friendly(BoardPos::new(2, 2), PieceType::Pawn);
        assert!(moves.contains(&BoardPos::new(2, 3)), "Pawn should move forward");
        assert!(moves.contains(&BoardPos::new(1, 3)), "Pawn should capture diagonal");
        assert!(!moves.contains(&BoardPos::new(3, 3)), "No enemy on right diagonal");
    }
}
