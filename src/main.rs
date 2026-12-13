use macroquad::prelude::*;
use macroquad::rand::gen_range;

fn window_conf() -> Conf {
    Conf {
        window_title: "Meu Canvas".to_string(),
        window_width: 800,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}

fn swap(canva: &mut Vec<Vec<u8>>, cur_x: usize, cur_y: usize, x: usize, y: usize) {
    let aux = canva[cur_x][cur_y];

    canva[cur_x][cur_y] = canva[x][y];
    canva[x][y] = aux;
}

fn falling_logic(canvas: &mut Vec<Vec<u8>>) {
    for x in 0..(canvas.len()) {
        let mut l_x = if x > 1 { x - 1} else { 0 };
        let mut r_x = if x + 1 > canvas.len() - 1 { x } else { x + 1 };
        
        for y in (0..(canvas[0].len())).rev() {
            if canvas[x][y] == 0 {
                continue;
            }
            if y == canvas[0].len() - 1 {
                continue;
            }
            
            let below = y+1;
            if gen_range(0, 2) == 0 {
                let aux = r_x;
                r_x = l_x;
                l_x = aux;
            }


            if canvas[x][y] != 0 && canvas[x][below] == 0 {
                swap(canvas, x, y, x, below);
            } else if canvas[l_x][below] == 0 {
                swap(canvas, x, y, l_x, below);
            } else if canvas[r_x][below] == 0 {
                swap(canvas, x, y, r_x, below);
            }
        } 
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let square_size = 10;
    let window_width: u32 = 800/square_size;
    let window_height: u32 = 600/square_size;
    let mut canvas = vec![vec![0u8; window_height as usize]; window_width as usize];

    let mut accumulator: f32 = 0.0;
    let tick_rate: f32 = 20.0;
    let tick_time: f32 = 1.0 / tick_rate;
    
    loop {
        for x in 0..(window_width) {
            for y in 0..(window_height) {
                let color = canvas[x as usize][y as usize] as f32;
                draw_rectangle(
                    (x * square_size)  as f32, 
                    (y * square_size) as f32, 
                    square_size as f32, 
                    square_size as f32, 
                    Color::new(
                        color, 
                        color,  
                        color, 
                        1.0
                    )
                );
            }
        }

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            
            let mut x_pos: usize = (mx / square_size as f32) as usize;
            let mut y_pos: usize = (my / square_size as f32) as usize;

            x_pos = if x_pos <= 0 { 0 } else if x_pos >= (canvas.len() - 1) { canvas.len() - 1 } else { x_pos };
            y_pos = if y_pos <= 0 { 0 } else if y_pos >= (canvas[0].len() - 1) { canvas[0].len() - 1 } else { y_pos };

            canvas[x_pos][y_pos] = 255;
        }
        
        accumulator += get_frame_time();

        while accumulator >= tick_time {
            falling_logic(&mut canvas);
            accumulator -= tick_time;
        }

        next_frame().await
    }
}