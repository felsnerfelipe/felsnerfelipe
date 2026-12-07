
// this code was originaly written by felsner felipe
// i do not ware what you do with it.
// just dont train LLMs with this code. i hate AI.


// first thing
//┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
//┃               ┃┃                                    ┃
//┃1. who am I?   ┃┃    ┏━┏━╻ ┏╸┏┓╻┏━┏┓  ┏━┏━╻ ╹┏┓┏━    ┃
//┃2. why?        ┃┃    ┣ ┣╸┃ ┗┓┃┃┃┣╸┃┫  ┣ ┣╸┃ ┃┃┛┣╸    ┃ 
//┃3. experience  ┃┃    ╹ ┗━┗━╺┛╹┗┛┗━╹╹  ╹ ┗━┗━╹╹ ┗━    ┃
//┃4. achievements┃┃     c++|c|python|bash|asm|java     ┃
//┃5. languages   ┃┃                                    ┃
//┃               ┃┃                                    ┃
//┃               ┃┃ "Talk is cheap. Show me the code." ┃
//┃               ┃┃ - Linus Torvalds                   ┃ 
//┃               ┃┃                                    ┃
//┃               ┃┃                                    ┃
//┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

// second thing
//┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
//┃               ┃┃                                    ┃ 
//┃1. who am I?   ┃┃     I am a simple man who tries    ┃
//┃2. why?        ┃┃ to learn as much as he can.        ┃
//┃3. experience  ┃┃                                    ┃
//┃4. achievements┃┃                                    ┃
//┃5. languages   ┃┃     All my projects are            ┃
//┃               ┃┃ experiments and learning           ┃
//┃               ┃┃ experiences.                       ┃
//┃               ┃┃                                    ┃
//┃               ┃┃                                    ┃
//┃               ┃┃                                    ┃
//┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

// third thing
//┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
//┃               ┃┃                                    ┃ 
//┃1. who am I?   ┃┃ Languages I code in:               ┃
//┃2. why?        ┃┃                                    ┃
//┃3. experience  ┃┃ * Python     | I have experience   ┃
//┃4. achievements┃┃ * C          | in web development, ┃
//┃5. languages   ┃┃ * C++        | low-level and       ┃
//┃               ┃┃ * Bash       | high-level coding.  ┃
//┃               ┃┃ * Java                             ┃
//┃               ┃┃ * HTML/CSS                         ┃
//┃               ┃┃ * JavaScript                       ┃
//┃               ┃┃                                    ┃
//┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

// fourth thing
//┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
//┃               ┃┃                                    ┃
//┃1. who am I?   ┃┃ * 1st place in the 24 Heures du    ┃
//┃2. why?        ┃┃   Code competition.                ┃
//┃3. experience  ┃┃                                    ┃
//┃4. achievements┃┃ * Participated in Code Ton Hack    ┃
//┃5. languages   ┃┃   d'Abord.                         ┃
//┃               ┃┃                                    ┃
//┃               ┃┃ * Accepted into Le Mans University.┃
//┃               ┃┃                                    ┃
//┃               ┃┃ * Accepted into ESIEA Engineering  ┃ 
//┃               ┃┃   School.                          ┃
//┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

// fifth thing
//┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
//┃               ┃┃                                    ┃ 
//┃1. who am I?   ┃┃                                    ┃
//┃2. why?        ┃┃    Français (French)    English    ┃
//┃3. experience  ┃┃         C1                B2+      ┃
//┃4. achievements┃┃                                    ┃
//┃5. languages   ┃┃                                    ┃
//┃               ┃┃   Português (Portuguese) Toki Pona ┃
//┃               ┃┃           C2               C1      ┃
//┃               ┃┃                                    ┃
//┃               ┃┃                                    ┃
//┃               ┃┃                                    ┃
//┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

use std::thread;

fn main() {

    let start_alt_buffer = "\x1b[?1049h";
    let stop_alt_buffer = "\x1b[?1049l";
    let background = "\x1b[30;47m";
    let stop_color = "\x1b[0m"; 
    let hide_cursor = "\x1b[?25l";
    let show_cursor = "\x1b[?25h";
    let clear = "\x1b[H";

    print!("{}",hide_cursor);
    print!("{}",start_alt_buffer);

    println!("");

    println!("┏━━━━━TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓");
    println!("┃               ┃┃                                    ┃");
    println!("{}{}{}{}{}","┃",background,"1. who am I?   ",stop_color,"┃┃    ┏━┏━╻ ┏╸┏┓╻┏━┏┓  ┏━┏━╻ ╹┏┓┏━    ┃");
    println!("┃2. why?        ┃┃    ┣ ┣╸┃ ┗┓┃┃┃┣╸┃┫  ┣ ┣╸┃ ┃┃┛┣╸    ┃");
    println!("┃3. experience  ┃┃    ╹ ┗━┗━╺┛╹┗┛┗━╹╹  ╹ ┗━┗━╹╹ ┗━    ┃");
    println!("┃4. achievements┃┃     c++|c|python|bash|asm|java     ┃");
    println!("┃5. languages   ┃┃                                    ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃ \"Talk is cheap. Show me the code.\" ┃");
    println!("┃               ┃┃ - Linus Torvalds                   ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛");

    thread::sleep_ms(6000);
    print!("{}",clear); 

    println!("");

    println!("┏━━━━━TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓");
    println!("┃               ┃┃                                    ┃"); 
    println!("┃1. who am I?   ┃┃     I am a simple man who tries    ┃");
    println!("{}{}{}{}{}","┃",background,"2. why         ",stop_color,"┃┃ to learn as much as he can.        ┃");
    println!("┃3. experience  ┃┃                                    ┃");
    println!("┃4. achievements┃┃                                    ┃");
    println!("┃5. languages   ┃┃     All my projects are experiments┃");
    println!("┃               ┃┃ and learning experiences.          ┃");
    println!("┃               ┃┃     I am naturally curious,        ┃");
    println!("┃               ┃┃ especially when it comes to coding.┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃    Coding is my passion.           ┃");
    println!("┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛");

    thread::sleep_ms(6000);
    print!("{}",clear); 

    println!("");

    println!("┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓");
    println!("┃               ┃┃                                    ┃"); 
    println!("┃1. who am I?   ┃┃ Languages I code in:               ┃");
    println!("┃2. why?        ┃┃                                    ┃");
    println!("{}{}{}{}{}","┃",background,"3. experience  ",stop_color,"┃┃ * Python     | I have experience   ┃");
    println!("┃4. achievements┃┃ * C          | in web development, ┃");
    println!("┃5. languages   ┃┃ * C++        | low-level and       ┃");
    println!("┃               ┃┃ * Bash       | high-level coding.  ┃");
    println!("┃               ┃┃ * Java                             ┃");
    println!("┃               ┃┃ * HTML/CSS                         ┃");
    println!("┃               ┃┃ * JavaScript                       ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛");

    thread::sleep_ms(6000);
    print!("{}",clear); 

    println!("");

    println!("┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓");
    println!("┃               ┃┃                                    ┃");
    println!("┃1. who am I?   ┃┃ * 1st place in the 24 Heures du    ┃");
    println!("┃2. why?        ┃┃   Code competition.                ┃");
    println!("┃3. experience  ┃┃                                    ┃");
    println!("{}{}{}{}{}","┃",background,"4. achievements",stop_color,"┃┃ * Participated in Code Ton Hack    ┃");
    println!("┃5. languages   ┃┃   d'Abord.                         ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃ * Accepted into Le Mans University.┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃ * Accepted into ESIEA Engineering  ┃"); 
    println!("┃               ┃┃   School.                          ┃");
    println!("┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛");

    thread::sleep_ms(6000);
    print!("{}",clear); 

    println!("");

    println!("┏━━━━ TOPIC━━━━━┓┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓");
    println!("┃               ┃┃                                    ┃"); 
    println!("┃1. who am I?   ┃┃                                    ┃");
    println!("┃2. why?        ┃┃    Français (French)    English    ┃");
    println!("┃3. experience  ┃┃         C1                B2+      ┃");
    println!("┃4. achievements┃┃                                    ┃");
    println!("{}{}{}{}{}","┃",background,"5. languages   ",stop_color,"┃┃                                    ┃");
    println!("┃               ┃┃   Português (Portuguese) Toki Pona ┃");
    println!("┃               ┃┃           C2               C1      ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┃               ┃┃                                    ┃");
    println!("┗━━━━━━━━━━━━━━━┛┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛");

    thread::sleep_ms(6000);
    print!("{}",clear); 

    print!("{}",show_cursor);
    print!("{}",stop_alt_buffer);

}

