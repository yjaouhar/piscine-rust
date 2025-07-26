pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    
for i in ['O','X']{
    if diagonals(i ,table) ||horizontal(i ,table)  || vertical(i ,table) {
       return  format!("player {} won" , i);
    }
}
format!("tie")
}

pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
    if table[0][0] == player && table[1][1] == player && table[2][2] == player {
        return true;
    } else if table[0][2] == player && table[1][1] == player && table[2][2] == player {
        return true;
    }
    false
}

pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    if table[0][0] == player && table[1][0] == player && table[2][0] == player {
        return true;
    } else if table[0][1] == player && table[1][1] == player && table[2][1] == player {
        return true;
    } else if table[0][2] == player && table[1][2] == player && table[2][2] == player {
        return true;
    }

    false
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    for i in table {
        let [a, b, c] = i;
        if a == player && b == player && c == player {
            return true;
        }
    }
    false
}
