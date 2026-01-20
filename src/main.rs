use gtk::prelude::*;
use gtk::{Align, Application, ApplicationWindow, Button, Grid, Label};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let app = Application::builder()
        .application_id("com.example.calc")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
   
    let display = Label::new(Some("0"));
    display.set_margin_bottom(10);
    display.set_halign(Align::End);
    display.set_valign(Align::Center);

    
    let display_text = Rc::new(RefCell::new(String::from("0")));
    let clear_next = Rc::new(RefCell::new(false));

    let display = display.clone();
    let display_text_clone = display_text.clone();

    
    let grid = Grid::new();
    grid.set_row_spacing(5);
    grid.set_column_spacing(5);
    grid.set_halign(Align::Center);
    grid.set_valign(Align::Center);

    grid.attach(&display, 0, 0, 3, 1);

   
    let buttons = [
        "7", "8", "9",
        "4", "5", "6",
        "1", "2", "3",
        "0", ".", "+",
        "-", "*", "/",
        "C", "=",
    ];

    for (i, &label) in buttons.iter().enumerate() {
        let btn = Button::with_label(label);
        let label_text = label.to_string();

        let display = display.clone();
        let display_text = display_text.clone();
        let clear_next = clear_next.clone();

        btn.connect_clicked(move |_| {
            let mut text = display_text.borrow_mut();

            if "0123456789.".contains(&label_text) {
                if *text == "0" || *clear_next.borrow() {
                    *text = label_text.clone();
                    *clear_next.borrow_mut() = false;
                } else {
                    // Prevent multiple decimals in one number
                    if label_text == "." {
                        let parts: Vec<&str> = text.split_whitespace().collect();
                        if let Some(last) = parts.last() {
                            if last.contains('.') {
                                return;
                            }
                        }
                    }
                    text.push_str(&label_text);
                }
                display.set_text(&text);
            } else if "+-*/".contains(&label_text) {
                if !text.ends_with(' ') {
                    text.push(' ');
                    text.push_str(&label_text);
                    text.push(' ');
                    display.set_text(&text);
                }
            } else if label_text == "C" {
                *text = String::from("0");
                *clear_next.borrow_mut() = false;
                display.set_text(&text);
            } else if label_text == "=" {
                
                let expr = text.clone();
                let parts: Vec<&str> = expr.split_whitespace().collect();

                if parts.len() == 3 {
                    let left = parts[0].parse::<f64>().unwrap_or(0.0);
                    let op = parts[1].chars().next().unwrap();
                    let right = parts[2].parse::<f64>().unwrap_or(0.0);

                    let result = match op {
                        '+' => left + right,
                        '-' => left - right,
                        '*' => left * right,
                        '/' => if right == 0.0 { f64::NAN } else { left / right },
                        _ => right,
                    };

                    *text = result.to_string();
                    *clear_next.borrow_mut() = true;
                    display.set_text(&text);
                }
            }
        });

        let col = (i % 3) as i32;
        let row = (i / 3) as i32 + 1;
        grid.attach(&btn, col, row, 1, 1);
    }

    
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Calculator")
        .default_width(300)
        .default_height(400)
        .child(&grid)
        .build();

    window.show();
}
