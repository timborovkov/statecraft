//! How real heads of government looked around 2000, by what anybody would recognise them by:
//! plain marks for a stylised sketch, written down only where they are widely known.
use super::*;

pub(super) type Known = (&'static str, u8, Hair, Color32, Beard, bool, Dress);
/// One line for each person: skin from light to dark, hair, its colour, beard, glasses, dress.
macro_rules! people {
    ($($name:literal: $skin:literal $hair:ident $color:ident $beard:ident $glasses:literal $dress:ident;)*) => {
        &[$(($name, $skin, Hair::$hair, $color, Beard::$beard, $glasses, Dress::$dress)),*]
    };
}
#[rustfmt::skip]
pub(super) const KNOWN: &[Known] = people! {
    "Abdelaziz Bouteflika": 2 Receding GREY Moustache false Suit;
    "Abdurrahman Wahid": 2 Short BLACK None true Collar;
    "Alberto Fujimori": 1 Short BLACK None true Suit;
    "Alexander Lukashenko": 0 Receding BLACK Moustache false Suit;
    "Ali Abdullah Saleh": 3 Short BLACK Moustache false Suit;
    "Ali Khamenei": 1 Turban BLACK Full true Robe;
    "Andrés Pastrana": 1 Swept GREY None false Suit;
    "Atal Bihari Vajpayee": 2 Swept WHITE None false Collar;
    "Bertie Ahern": 0 Short GREY None false Suit;
    "Bill Clinton": 0 Swept GREY None false Suit;
    "Bülent Ecevit": 1 Swept BLACK Moustache false Suit;
    "Chandrika Kumaratunga": 2 Long BLACK None false Robe;
    "Davíð Oddsson": 0 Curly GREY None false Suit;
    "Eduard Shevardnadze": 0 Receding WHITE None false Suit;
    "Eduardo Frei Ruiz-Tagle": 1 Receding GREY None false Suit;
    "Ehud Barak": 1 Short BROWN None false Suit;
    "Emomali Rahmonov": 1 Short BLACK None false Suit;
    "Ernesto Zedillo": 1 Short BLACK None true Suit;
    "Fahd bin Abdulaziz": 2 Cloth BLACK Moustache false Robe;
    "Fernando Henrique Cardoso": 1 Swept GREY None false Suit;
    "Fernando de la Rúa": 1 Swept GREY None false Suit;
    "Fidel Castro": 1 Short GREY Full false Uniform;
    "Gerhard Schröder": 0 Short BROWN None false Suit;
    "Goh Chok Tong": 1 Short BLACK None false Suit;
    "Guy Verhofstadt": 0 Swept BROWN None false Suit;
    "Göran Persson": 0 Receding GREY None true Suit;
    "Hafez al-Assad": 1 Receding GREY Moustache false Suit;
    "Hassanal Bolkiah": 2 Short BLACK Moustache false Suit;
    "Helen Clark": 0 Short BROWN None false Suit;
    "Heydar Aliyev": 1 Receding GREY None false Suit;
    "Hosni Mubarak": 2 Swept BLACK None false Suit;
    "Hugo Chávez": 3 Short BLACK None false Suit;
    "Hun Sen": 2 Short BLACK None true Suit;
    "Isaias Afwerki": 4 Short BLACK Moustache false Suit;
    "Jean Chrétien": 0 Short GREY None false Suit;
    "Jean-Claude Juncker": 0 Swept BROWN None true Suit;
    "Jerry Rawlings": 3 Short BLACK Full false Suit;
    "Jiang Zemin": 1 Swept BLACK None true Suit;
    "John Howard": 0 Receding GREY None true Suit;
    "Joseph Estrada": 2 Swept BLACK Moustache false Collar;
    "José María Aznar": 1 Short BLACK Moustache false Suit;
    "Keizō Obuchi": 1 Short BLACK None true Suit;
    "Kim Jong Il": 1 Swept BLACK None true Collar;
    "King Mohammed VI": 2 Short BLACK None false Suit;
    "Laurent-Désiré Kabila": 5 Receding BLACK None false Collar;
    "Leonid Kuchma": 0 Receding FAIR None false Suit;
    "Lionel Jospin": 0 Curly WHITE None true Suit;
    "Mahathir Mohamad": 2 Receding GREY None true Suit;
    "Massimo D'Alema": 1 Short GREY Moustache false Suit;
    "Meles Zenawi": 4 Receding BLACK Full false Suit;
    "Muammar Gaddafi": 3 Curly BLACK None false Robe;
    "Nursultan Nazarbayev": 1 Short BLACK None false Suit;
    "Omar al-Bashir": 4 Short BLACK Moustache false Uniform;
    "Pervez Musharraf": 2 Short BLACK None true Uniform;
    "Poul Nyrup Rasmussen": 0 Receding GREY Full false Suit;
    "René Préval": 4 Receding GREY Full false Suit;
    "Robert Mugabe": 5 Receding BLACK Moustache true Suit;
    "Saddam Hussein": 2 Short BLACK Moustache false Uniform;
    "Sam Nujoma": 5 Short GREY Full true Suit;
    "Selim Hoss": 1 Receding GREY None true Suit;
    "Sheikh Jaber al-Ahmad Al Sabah": 2 Cloth BLACK Full false Robe;
    "Sheikh Zayed bin Sultan Al Nahyan": 3 Cloth BLACK Full false Robe;
    "Slobodan Milošević": 0 Swept WHITE None false Suit;
    "Sultan Qaboos bin Said": 2 Turban GREY Full false Robe;
    "Thabo Mbeki": 4 Short GREY Full false Suit;
    "Than Shwe": 2 Short BLACK None true Uniform;
    "Tony Blair": 0 Short BROWN None false Suit;
    "Viktor Orbán": 0 Short BLACK None false Suit;
    "Vladimir Putin": 0 Receding FAIR None false Suit;
    "Wim Kok": 0 Short GREY None false Suit;
    "Zine El Abidine Ben Ali": 2 Swept BLACK None false Suit;
};
