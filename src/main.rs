/*
TODO: 
- Formattare meglio il tutto: mettere un conteggio di tutte le risorse fatte durante l'esecuzione,
lorde e nette (escludendo le risorse spese per iltraining delle truppe)
- Aggiungere un print delle risorse nella fortezza ad ogni loop
- Sistemare la questione delle date x il reroll

*/

use rand::seq::SliceRandom; // brings in choose()
use rand::thread_rng;
use tokio::time::sleep;


use std::{time::Duration, u32};

use sf_api::{self, command::Command, gamestate::{self, fortress::{Fortress, FortressResourceType, FortressUnit, FortressUnitType}, items::ResourceType, GameState}, session::Session};

fn print_gamestate(gs: &sf_api::gamestate::GameState){
    println!("================= Character Info =================");
    println!("Name       : {}", gs.character.name);
    println!("Level      : {}", gs.character.level);
    println!(
        "Silver     : {} ({} gold + {} silver)", 
        gs.character.silver, 
        gs.character.silver / 100, 
        gs.character.silver % 100
    );
    println!("Mushrooms  : {}", gs.character.mushrooms);
    println!(
        "Experience : {} / {} ({} to next level)", 
        gs.character.experience,
        gs.character.next_level_xp,
        gs.character
            .next_level_xp
            .saturating_sub(gs.character.experience) // avoids negative numbers
    );
    println!("Honor      : {}", gs.character.honor);
    println!("Rank       : {}", gs.character.rank);
    println!("==================================================");
}

async fn gather_resources(gs: &mut GameState, character: &mut Session){
    let fortress = gs.fortress.as_ref().unwrap();
    let resources = fortress.resources.clone();
    let wood_current = resources[FortressResourceType::Wood].current;
    let stone_current = resources[FortressResourceType::Stone].current;

    

    println!("# INFO # La nostra fortezza ha {} legno e {} pietra.", wood_current, stone_current);
    println!("# INFO # Il nostro personaggio ha {} di esperienza", gs.character.experience);

    println!("### COMMAND:GATHER RESOURCES ### Raccolgo risorse...");

    let gather_response = character.send_command(Command::FortressGather { resource: (FortressResourceType::Wood) }).await.unwrap();
    gs.update(gather_response);
    let gather_response = character.send_command(Command::FortressGather { resource: (FortressResourceType::Stone) }).await.unwrap();
    gs.update(gather_response);
    let gather_response = character.send_command(Command::FortressGather { resource: (FortressResourceType::Experience) }).await.unwrap();
    gs.update(gather_response);

    let fortress = gs.fortress.as_ref().unwrap();
    let resources = fortress.resources.clone();
    let wood_current = resources[FortressResourceType::Wood].current;
    let stone_current = resources[FortressResourceType::Stone].current;

    println!("# INFO # La nostra fortezza ha {} legno e {} pietra.", wood_current, stone_current);
    println!("# INFO # Il nostro personaggio ha {} di esperienza", gs.character.experience);
}

async fn train_soldiers(gs: &mut GameState, character: &mut Session){
    let fortress = gs.fortress.as_ref().unwrap();

    let my_fortress_units = fortress.units.clone();
    let soldiers = &my_fortress_units[FortressUnitType::Soldier];

    println!("# INFO # La nostra fortezza ha {}/{} soldati", soldiers.count, soldiers.limit);
    println!("# INFO # I soldati in addestramento sono {}", soldiers.in_training);

    let n_soldiers_to_train = soldiers.limit - soldiers.in_training - soldiers.count;
    println!("# INFO # C'è spazio per l'addestramento di {} soldati", n_soldiers_to_train);

    if(n_soldiers_to_train > 0){
        let resources = fortress.resources.clone();
        let wood_current = resources[FortressResourceType::Wood].current;
        let stone_current = resources[FortressResourceType::Stone].current;
        
        let training_soldiers_cost_wood = u64::from(n_soldiers_to_train)*soldiers.training.cost.wood;
        let training_soldiers_cost_stone = u64::from(n_soldiers_to_train)*soldiers.training.cost.stone;
        println!("# INFO # Il costo di {n_soldiers_to_train} soldati è di {}/{} legno e {}/{} pietra.", training_soldiers_cost_wood, wood_current, training_soldiers_cost_stone, stone_current);

        if training_soldiers_cost_wood < wood_current {
            if training_soldiers_cost_stone < stone_current {
                println!("### COMMAND:TRAIN SOLDIERS ### Addestro {} soldati", n_soldiers_to_train);
                let traning_soldiers_response = character.send_command(Command::FortressBuildUnit { unit: (FortressUnitType::Soldier), count: (n_soldiers_to_train.into()) }).await.unwrap();
                gs.update(traning_soldiers_response);

                let fortress = gs.fortress.as_ref().unwrap();
                let my_fortress_units = fortress.units.clone();
                let soldiers = &my_fortress_units[FortressUnitType::Soldier];

                println!("# INFO #  I soldati in addestramento sono {}", soldiers.in_training);
            }
            else {
                println!("# INFO # Non c'è abbastanza pietra per addestrare!");
            }
        } else{
            println!("# INFO #Non c'è abbastanza legno per addestrare!");
        }
        
        

    }

}

async fn get_ready_soldiers(gs: &GameState) -> u16{
    let fortress = gs.fortress.as_ref().unwrap();
    let my_fortress_units = fortress.units.clone();
    let soldiers = &my_fortress_units[FortressUnitType::Soldier];

    return soldiers.count;
}

async fn get_soldiers_level(gs: &GameState) -> u16{
    let fortress = gs.fortress.as_ref().unwrap();
    let my_fortress_units = fortress.units.clone();
    let soldiers = &my_fortress_units[FortressUnitType::Soldier];

    return soldiers.level;
}


#[tokio::main]
async fn main(){
    //  Login
    //my_login().await;
    
    let account = sf_api::sso::SFAccount::login(
        "your_username".to_string(),
        "your_password".to_string()
    ).await.unwrap();

    let mut characters = account.characters().await.unwrap();

    println!("Enter the number of the character you want to play");

    for (i, char_result) in characters.iter().enumerate() {
        match char_result {
            Ok(character_session) => {
                println!("{}) - {}", i, character_session.username());
                
                // Use character_session here
            }
            Err(err) => {
                eprintln!("Failed to load a character: {:?}", err);
            }
        }
    }


    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read input");

    // Convert the string to an integer
    let choice: usize = input.trim().parse().expect("Please enter a valid number");

    let mut character = characters.remove(choice).unwrap();
    println!("Nice! You have chosen {}", character.username());

    let login_response = character.login().await.unwrap();

    let mut gs= GameState::new(login_response.clone()).unwrap();

    let mut start_time = gs.server_time().current().and_utc().timestamp_millis();

    // Gather resources for the first time, then once every 10 minutes
    gather_resources(&mut gs, &mut character).await;

    loop{
        let current_time = gs.server_time().current().and_utc().timestamp_millis();
        //Raccolgo risorse ogni 10 minuti
        if(current_time > start_time + 600000){
            gather_resources(&mut gs, &mut character).await;
            start_time = current_time;
        } else{
            println!("# INFO # Aspetta {} minuti prima di raccogliere di nuovo le risorse ", (start_time + 600000 - current_time)/60000);
        }

        // Traino soldati se possibile
        train_soldiers(& mut gs, &mut character).await;


        let ready_soldiers = get_ready_soldiers(&gs).await;

        // Se posso attaccare
        if ready_soldiers > 0{
            let player_id = gs.fortress.as_ref().unwrap().attack_target.as_ref().unwrap().clone();

            let fortress_player_look_up = character.send_command(Command::ViewPlayer{ident: player_id.to_string()}).await.unwrap();
            gs.update(fortress_player_look_up).unwrap();

            let mut fortress_enemy_player = gs.lookup.lookup_pid(player_id).unwrap().clone();

            println!("# INFO # Il nome del giocatore della fortezza nemica è {}", fortress_enemy_player.name);
            let enemy_fortress = fortress_enemy_player.fortress.as_mut().unwrap().clone();
            println!("# INFO # La fortezza nemica ha {} legno e {} pietra", enemy_fortress.fortress_wood, enemy_fortress.fortress_stone);
            println!("# INFO # La fortezza nemica ha muri di livello {}", fortress_enemy_player.wall_combat_lvl);
            println!("# INFO # La fortezza nemica ha {} arcieri di livello {}", enemy_fortress.fortress_archers, enemy_fortress.fortress_archers_lvl);
            if enemy_fortress.fortress_has_mages {
                println!("# INFO # La fortezza nemica ha maghi di livello {}", enemy_fortress.fortress_mages_lvl);
            }
            else{
                println!("# INFO # La fortezza nemica non ha maghi.");
            }
            
            if (enemy_fortress.fortress_archers == 0 && !enemy_fortress.fortress_has_mages){
                let mut n_soldiers_attack = 0;

                let enemy_wall_levels = fortress_enemy_player.wall_combat_lvl;
                let soldiers_level = get_soldiers_level(&gs).await;
                if soldiers_level - enemy_wall_levels > 5{
                    //Basta solo un soldato
                    n_soldiers_attack = 1;
                }
                else if (soldiers_level - enemy_wall_levels) == 5{
                    n_soldiers_attack = 3;
                }
                
                if(n_soldiers_attack > 0){
                    if (ready_soldiers >= n_soldiers_attack){
                        println!("### COMMAND:ATTACK ### Attacco con {} soldati", n_soldiers_attack);
                        let attack_response = character.send_command(Command::FortressAttack { soldiers: (n_soldiers_attack.into()) }).await.unwrap();
                        gs.update(attack_response);
                    } else{
                        println!("# INFO # Non hai abbastanza soldati per attaccare questo avversario. Aspetta!");
                    }
                }
            } else {
                println!("# INFO # Il nemico ha maghi e arcieri, proviamo a rerollare");
                let reroll_time = gs.fortress.as_ref().unwrap().attack_free_reroll.unwrap().timestamp_millis(); 

                // TODO: server time è in UTC+1. reroll time è in locale (UTC-1 nel mio caso, Portogallo)
                // Trova il modo di fare di meglio
                if reroll_time + 7200000 < current_time{
                    let reroll_response = character.send_command(Command::FortressNewEnemy { use_mushroom: (false) }).await.unwrap();
                    gs.update(reroll_response);
                    println!("### COMMAND:REROLL ###: Rerollo!");
                }
                else{
                    println!("# INFO # Devi aspettare {} minuti prima di rerollare!", (reroll_time + 7200000 - current_time)/60000);
                }
            }
        } else {
            println!("# INFO # Non posso attaccare: non ci sono soldati disponibili");
        }
        
        let update_response = character.send_command(Command::Update).await.unwrap();
        gs.update(update_response);
        println!("{}", gs.server_time().current().time());
        sleep(Duration::from_millis(15500)).await;
    }
    
}