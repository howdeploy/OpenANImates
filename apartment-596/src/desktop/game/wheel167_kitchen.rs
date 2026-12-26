//! Contextual kitchen glyphs. No menu, action, or gameplay state is mutated.
use super::{Action,Object,Room,Icon};
use super::super::{appliances::Tool,beverages,galley,kitchen::{Phase,CUTS},snacks::RecipeId,free_placement::Held};
use Icon as I;

fn snack(recipe:RecipeId)->Icon{
    match recipe{
        RecipeId::Ramen|RecipeId::Farfalle=>I::WkBowl,
        RecipeId::Sandwich=>I::WkSandwich,
        RecipeId::Toast=>I::WkToast,
        RecipeId::IceCream=>I::WkIceCream,
        RecipeId::Cookies=>I::WkCookie,
        RecipeId::FruitBowl=>I::WkFruit,
    }
}
pub(super) fn kitchen167(room:&Room,obj:Object,action:Action)->Option<(Icon,u8)>{
    use Action::*;
    use Object::*;
    let k=&room.kitchen;
    let g=&k.galley;
    let i=match (obj,action){
        // "Inspect" is a transport verb in old content, never our semantic key by itself.
        (Station(galley::MACHINE)|Appliance(Tool::Blender)|Tea(4..=5),Inspect)
            if room.mug_source120(obj).is_some()
                || matches!(obj,Tea(4..=5)) && matches!(obj,Tea(j) if room.can_transfer_tea115(j))=>I::WkTransfer,
        (Station(galley::MACHINE),LatteArt(1))=>I::WkArtHeart,
        (Station(galley::MACHINE),LatteArt(2))=>I::WkArtRosetta,
        (Station(galley::MACHINE),LatteArt(3))=>I::WkArtTulip,
        (Station(galley::MACHINE),Inspect) if g.coffee>=5.=>I::WkSipMug,
        (Station(galley::MACHINE),Inspect)=>I::WkEspresso,
        (Station(galley::MACHINE),On)=>I::WkLatte,

        (Station(n @ 0..=3),Inspect)=>if g.open[n]{I::ClosedDrawer}else{I::Drawer},
        (Station(n @ 0..=3),On) if g.toppings&(1<<n)!=0=>[I::WkTomatoMinus,I::WkCheeseMinus,I::WkBasilMinus,I::WkMushroomMinus][n],
        (Station(n @ 0..=3),On)=>[I::WkTomatoPlus,I::WkCheesePlus,I::WkBasilPlus,I::WkMushroomPlus][n],
        (Station(galley::OVEN),On) if g.oven>=12.=>I::WkPizzaServe,
        (Station(galley::OVEN),On)=>I::WkPizzaBake,
        (Station(galley::OVEN),Inspect|Open|Close)=>if g.open[galley::OVEN]||action==Close{I::WkOvenClose}else{I::WkOvenOpen},
        (Station(galley::SINK),Inspect)=>I::WkRinse,
        (Station(galley::KETTLE),Inspect) if g.kettle>=4.=>I::WkTransfer,
        (Station(galley::KETTLE),Inspect)=>I::WkKettle,
        (Station(galley::HOOD),On)=>if g.hood_lamp{I::WkLampOff}else{I::WkLampOn},
        (Station(galley::HOOD),Off)=>I::WkFanStop,
        (Station(galley::HOOD),Inspect)=>match g.fan_speed{1=>I::WkFan2,2=>I::WkFan3,_=>I::WkFan1},
        (Station(10|11),Inspect)=>I::WkHeat,
        (Station(10|11),Off)=>I::WkHeatOff,
        (Station(12),Inspect)=>I::WkOvenMode,
        (Pan,Inspect) if !k.fry.cooking=>I::WkEggs,
        (Pan,Inspect) if k.fry.pancake && !k.fry.flipped && k.fry.time>=4.=>I::WkFlip,
        (Pan,Inspect)=>I::WkPlate,
        (Pan,On)=>I::WkPancakes,
        (Stove,Inspect) if k.phase==Phase::Loaded=>I::WkServe,
        (Stove,Inspect) if k.phase==Phase::Ready=>I::WkBowl,
        (Stove,Inspect)=>I::WkIngredientIn,
        (Stove,On)=>I::WkHeat,
        (Stove,Off) if g.help=>I::Close,
        (Stove,Off)=>I::WkPause,
        (Prep,Inspect) if k.phase==Phase::Carried=>I::WkIngredientIn,
        (Prep,Inspect) if k.cuts==CUTS=>I::WkDishTake,
        (Prep,Inspect)=>I::WkSlice,
        (FridgeFood,Inspect) if k.phase==Phase::Carried=>I::Return,
        (FridgeFood,Inspect)=>I::WkFruit,
        (Fridge(_)|KitchenCabinet(_),Open)=>I::WkOvenOpen,
        (Fridge(_)|KitchenCabinet(_),Close)=>I::WkOvenClose,
        (FreezerTray(_),Open)=>I::Drawer,
        (FreezerTray(_),Close)=>I::ClosedDrawer,
        (FridgeNote(_),Inspect)=>I::Check,
        (Tea(0..=2),Inspect)=>I::Tea,
        (Tea(3),Inspect)=>I::WkKettle,
        (Tea(4..=5),Inspect)=>I::WkSipMug,
        (Cookbook,Inspect)=>I::Book,
        (Snack,Inspect) if g.snacks.ready.is_none()=>snack(g.snacks.selected),
        (Snack,On) if g.snacks.ready.is_none()=>I::WkNextRecipe,
        (Snack|Soup|Plate,On)=>I::WkServe,
        (Snack|Soup|Plate|Station(galley::TABLE),Inspect)=>I::WkEat,
        (Snack|Soup|Plate|Station(galley::TABLE)|LooseMeal(_),TakeMeal)=>I::WkDishTake,
        (Snack|Soup|Plate|Station(galley::TABLE),PutMeal)=>I::WkDishSet,
        (_,OfferMeal)=>I::WkServe,
        (_,OfferDrink)=>I::WkOfferDrink,

        (Appliance(tool),Off) if g.appliances.running(tool)=>I::Stop,
        (Appliance(_),Off)=>I::WkClear,
        (Appliance(Tool::Toaster),Inspect) if g.appliances.ready(Tool::Toaster)=>I::WkPlate,
        (Appliance(Tool::Toaster),Inspect)=>I::WkToast,
        (Appliance(Tool::Blender),Inspect) if g.appliances.ready(Tool::Blender)=>I::WkTumbler,
        (Appliance(Tool::Blender),Inspect)=>I::WkBlender,
        (Appliance(Tool::Frother),Inspect) if g.appliances.ready(Tool::Frother)=>I::WkTumbler,
        (Appliance(Tool::Frother),Inspect)=>I::WkFrother,
        (Appliance(Tool::Frother),On)=>I::WkFoam,
        (Microwave(_),Open) if k.microwave.powered()=>I::WkPause,
        (Microwave(_),Open)=>I::WkOvenOpen,
        (Microwave(_),Close)=>I::WkOvenClose,
        (Microwave(_),TakeMeal)=>I::WkDishTake,
        (Microwave(_),PutMeal)=>I::WkDishSet,
        (Microwave(_),On)=>I::WkHeat,
        (Microwave(_),Off)=>I::Stop,
        (Microwave(_),Move)=>I::Clock,

        (StockFood(n),Inspect) if k.stock.held==Some(n)=>I::Return,
        (StockFood(5|10|11),Inspect)=>I::WkFruit,
        (StockFood(_),Inspect)=>I::WkPackage,
        (StockLanding,Inspect|Move|Close)=>room.stock_wheel_icon167(action),
        (BeverageSpot(_),SetCup)=>I::WkDrinkSet,
        (BeverageSpot(_),On)=>I::WkOfferDrink,
        (Beverage(beverages::MIXED),On)=>I::WkDose,
        (Beverage(beverages::MIXED),Move)=>I::WkTopUp,
        (Beverage(beverages::MIXED),Inspect)=>if k.beverages.flavor_hand==Some(0){I::WkIce}else{I::WkCitrus},
        (Beverage(beverages::MIXED),Off)=>I::WkClear,
        (Beverage(beverages::MIXED),TakeCup|Drink)=>I::WkTumbler,
        (Beverage(beverages::MIXED),SetCup)=>I::Return,
        (Beverage(n),TakeCup)=>if drinks_can(n){I::WkCan}else{I::WkBottle},
        (Beverage(n),Open)=>if drinks_can(n){I::WkCanOpen}else{I::WkBottleOpen},
        (Beverage(n),Drink) if n<beverages::COUNT && !k.beverages.held_view119(n).1=>I::WkOpenSip,
        (Beverage(_),Drink)=>I::WkTumbler,
        (Beverage(n),Inspect)=>if drinks_can(n){I::WkInspectCan}else{I::WkInspectBottle},
        (Beverage(_),Push)=>I::WkCrush,
        (Beverage(_),Off)=>I::WkRecycle,
        (Beverage(_),SetCup)=>I::Return,
        (BarFlavor(0),_)=>I::WkIce,
        (BarFlavor(_),_)=>I::WkCitrus,
        (FreePlacement,SetCup) if matches!(room.free_hand(),Some(Held::Drink(_)))=>I::WkDrinkSet,
        (FreePlacement,PutMeal)=>I::WkDishSet,
        (Mug,Drink)=>I::WkSipMug,
        (Mug,PourCoffee)=>I::WkEspresso,
        (Mug,PourTea)=>I::Tea,
        (Mug,CancelPour)=>I::Close,
        (Mug,TakeCup)=>I::TakeMug,
        (Mug,SetCup)=>I::SetMug,
        (Mug,Move)=>I::SipMove,
        (Kitchen|DiningTable,PutMeal)=>I::WkDishSet,
        (Kitchen|DiningTable,SetCup)=>I::SetMug,
        _=>return None,
    };
    Some((i,0))
}

fn drinks_can(i:usize)->bool{beverages::wheel_can167(i)}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn same_action_different_wheel_semantics(){
        let mut r=Room::default();
        let machine=Object::Station(galley::MACHINE);
        let hood=Object::Station(galley::HOOD);
        let at=|r:&Room,o,a|kitchen167(r,o,a).map(|x|x.0 as u8);
        assert_eq!(at(&r,machine,Action::On),Some(I::WkLatte as u8));
        assert_eq!(at(&r,machine,Action::Inspect),Some(I::WkEspresso as u8));
        assert_eq!(at(&r,hood,Action::On),Some(I::WkLampOn as u8));
        assert_eq!(at(&r,hood,Action::Inspect),Some(I::WkFan1 as u8));
        assert_eq!(at(&r,Object::Lamp,Action::On),None);
        r.kitchen.galley.coffee=5.2;r.kitchen.galley.latte=true;
        assert_eq!(at(&r,machine,Action::Inspect),Some(I::WkSipMug as u8));
        let art=[I::WkArtHeart,I::WkArtRosetta,I::WkArtTulip];
        for (i,icon) in art.into_iter().enumerate(){
            assert_eq!(at(&r,machine,Action::LatteArt(i as u8+1)),Some(icon as u8));
        }
        assert_ne!(at(&r,Object::Beverage(0),Action::Off),at(&r,Object::Appliance(Tool::Toaster),Action::Off));
    }
}

