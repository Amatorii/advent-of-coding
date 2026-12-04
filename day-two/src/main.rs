use std::{fs};

static WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

struct Robot {
    robot_position: usize,
    robot_distance: usize,
}

impl Robot {
    fn move_robot(&mut self, waypoint: char){
        self.robot_position = (self.robot_position + 1) % WAYPOINTS.len();
        self.robot_distance += 1;
        while WAYPOINTS[self.robot_position] != waypoint {
            self.robot_position = (self.robot_position + 1) % WAYPOINTS.len();
            self.robot_distance += 1;
        }
    }
}

fn main() {
    let path = r"H:\Documents\CodingStuff\advent-of-coding\day-two\src\path.txt";
    let contents = fs::read_to_string(path)
        .expect("Should be a list of waypoints");

    let mut robot = Robot {
        robot_distance: 0,
        robot_position: 0
    };
    
    let mut new_instructions: Vec<char> = contents.chars().collect();

    new_instructions.sort_by_key(|c| {
    WAYPOINTS
        .iter()
        .position(|w: &char| w == c)
        .unwrap_or(WAYPOINTS.len()) // chars not in WAYPOINTS go last
    });

    new_instructions.reverse();
    new_instructions.sort_by_key(|&instruction| instruction != 'r');
    
    for c in new_instructions{
        robot.move_robot(c);
    }
    
    println!("Total Distance: {}", robot.robot_distance);
}