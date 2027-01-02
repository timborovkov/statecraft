//! How the real heads of government of 2000 look, by what anybody would recognise them by:
//! plain marks for a stylised sketch, never a likeness. Every line names the picture it was
//! written from: the lead picture of the person's page on Wikipedia, seen on 31 December
//! 2026 or 1 January 2027, to be found as `https://commons.wikimedia.org/wiki/File:<name>` or, where Commons
//! has none, under the same name on the English Wikipedia. Many of those pictures were taken
//! years before or after, so hair is as grey as the age in 2000 suggests, and where a person
//! is known to have dressed or worn a beard differently in office, the line says how then.
use super::*;

pub(super) type Known = (
    &'static str,
    u8,
    Hair,
    Color32,
    Beard,
    bool,
    Dress,
    &'static str,
);
/// One line for each person: skin from light to dark, hair, its colour, beard, glasses, dress
/// and the picture.
macro_rules! people {
    ($($name:literal: $skin:literal $hair:ident $color:ident $beard:ident $glasses:literal $dress:ident $file:literal;)*) => {
        &[$(($name, $skin, Hair::$hair, $color, Beard::$beard, $glasses, Dress::$dress, $file)),*]
    };
}
#[rustfmt::skip]
pub(super) const KNOWN: &[Known] = people! {
    "Abdelaziz Bouteflika": 2 Receding GREY Moustache false Suit "Abdelaziz_Bouteflika_casts_his_ballot_in_May_10th's_2012_legislative_election_(cropped).jpg";
    "Abdou Diouf": 5 Short GREY None false Suit "Abdou_Diouf.jpg";
    "Abdurrahman Wahid": 2 Cap BLACK None true Suit "President_Abdurrahman_Wahid_-_Indonesia.jpg";
    "Adolf Ogi": 0 Swept BROWN None false Suit "ETH-BIB-Adolf_Ogi_(cropped).tif";
    "Ahmad Tejan Kabbah": 4 Bald GREY None true Suit "Ahmad_Tejan_Kabbah_2002.jpg";
    "Alberto Fujimori": 1 Short BLACK None true Suit "Visit_of_Alberto_Fujimori,_President_of_Peru,_to_the_CEC_(cropped).jpg";
    "Alexander Lukashenko": 0 Receding BLACK Moustache false Suit "Lukashenka_portrait_2020.jpg";
    "Alfonso Portillo": 1 Swept BLACK Moustache false Suit "Foto_oficial_de_Alfonso_Portillo.jpg";
    "Ali Abdullah Saleh": 3 Short BLACK Moustache false Suit "Nicole_Fontaine_and_Ali_Abdullah_Saleh,_2000_(1)_(cropped2).jpg";
    "Ali Khamenei": 1 Turban BLACK Full true Robe "Ali_Khamenei_Nowruz_message_official_portrait_1397_02_(3_x_4_cropped).jpg";
    "Alpha Oumar Konaré": 4 Cap WHITE None false Robe "Konare27022007.jpg";
    "Andris Šķēle": 0 Short BROWN Full false Suit "Andris_Šķēle,_10._Saeimas_portrets.jpg";
    "Andrius Kubilius": 0 Receding FAIR None true Suit "Kubilius_EC_Portrait_2024.jpg";
    "Andrés Pastrana": 1 Swept GREY Moustache false Suit "Andres_Pastrana_Arango_(2001).jpg";
    "Ange-Félix Patassé": 5 Short GREY Full false Suit "Ange-Félix_Patassé_(cropped)_in_2001.jpg";
    "António Guterres": 0 Swept BROWN None false Suit "Beate_Meinl-Reisinger_New-York_visit_-_March_2025_-_MGR8622_(cropped_1).jpg";
    "Aram Sargsyan": 1 Short BLACK None false Suit "Aram_Sargsyan_2010.jpg";
    "Arnoldo Alemán": 1 Receding GREY None true Suit "Arnoldo_Alemán_(cropped).JPG";
    "Askar Akayev": 2 Bald BLACK None true Suit "Askar_Akaev_MoscowRia_08-2016_(cropped_2).jpg";
    "Atal Bihari Vajpayee": 2 Swept WHITE None false Collar "Atal_Bihari_Vajpayee_(crop_2).jpg";
    "Azali Assoumani": 3 Short BLACK None false Suit "Azali_Assoumani_in_New_York_City_on_September_19,_2023_-_53199606411_(cropped).jpg";
    "Bakili Muluzi": 5 Receding GREY None true Suit "Bakili_Muluzi_Dialogue_(cropped).jpg";
    "Barak Sopé": 5 Curly GREY None true Suit "Barak_Sope_2000.jpg";
    "Bartholomew Ulufa'alu": 5 Curly BLACK Moustache false Collar "Bartholomew_ULUFA'ALU_visit_(cropped).jpg";
    "Basdeo Panday": 3 Swept GREY None true Suit "Basdeo_Panday_with_Mikko_Pyhälä_(Ambassador_of_Finland)_(cropped).jpg";
    "Benjamin Mkapa": 5 Receding GREY None true Suit "Benjamin_Mkapa_2010-05-07.jpg";
    "Bertie Ahern": 0 Short GREY None false Suit "Bertie_Ahern,_October_2024_(cropped).jpg";
    "Bharrat Jagdeo": 3 Receding BLACK None true Suit "Jabdeo_2022_(cropped).jpg";
    "Bill Clinton": 0 Swept GREY None false Suit "Bill_Clinton.jpg";
    "Blaise Compaoré": 4 Short BLACK None false Suit "Blaise_Compaoré_2014-08-05.jpg";
    "Bülent Ecevit": 1 Swept BLACK Moustache true Suit "Bülent_Ecevit-Davos_2000_cropped.jpg";
    "Carlos Roberto Flores": 2 Short BLACK None true Suit "Carlos_Flores_Facusse.JPG";
    "Carlos Veiga": 3 Short BLACK None true Suit "Carlos_Veiga_1998_(2).png";
    "Chandrika Kumaratunga": 2 Long BLACK None false Robe "Chandrika_Kumaratunga_with_PM_Modi_(cropped).jpg";
    "Charles Taylor": 4 Short BLACK Moustache false Suit "Charles_Taylor_1984_mugshot_(cropped).jpg";
    "Chuan Leekpai": 2 Swept BLACK None true Suit "Abhisit_and_Chuan_(cropped).jpg";
    "Costas Simitis": 1 Receding GREY None false Suit "Costas_Simitis_2003.jpg";
    "Daniel arap Moi": 5 Short GREY None false Suit "Daniel_Arap_Moi_in_October_25th,_1999_(cropped).jpg";
    "Davíð Oddsson": 0 Curly GREY None false Suit "Davíð_Oddsson_2001.jpg";
    "Denis Sassou Nguesso": 4 Short BLACK None false Suit "Denis_Sassou_Nguesso_on_April_29,_2026_(cropped).jpg";
    "Didier Ratsiraka": 3 Short BLACK None false Suit "Didier_Ratsiraka_1997.jpg";
    "Dumitru Braghiş": 0 Short BROWN None false Suit "Braghis.jpg";
    "Eddie Fenech Adami": 0 Short GREY None true Suit "Edward_Fenech_Adami_(3x4_cropped).jpg";
    "Eduard Shevardnadze": 0 Receding WHITE None false Suit "Eduard_shevardnadze_(cropped).jpg";
    "Eduardo Frei Ruiz-Tagle": 1 Swept BLACK None false Suit "Retrato_Oficial_Presidente_Eduardo_Frei_Ruiz-Tagle_1994_(cropped).jpg";
    "Ehud Barak": 1 Short BLACK None false Suit "Ehud_Barak_1999.jpg";
    "Emomali Rahmonov": 1 Short BLACK None false Suit "Emomali_Rahmon_in_2026.jpg";
    "Ernesto Zedillo": 1 Short BLACK None true Suit "Ernesto_Zedillo_Ponce_de_Leon_Official_Photo_1999_(cropped)(2).jpg";
    "Fahd bin Abdulaziz": 2 Cloth BLACK Full false Robe "Fahd_of_Saudi_Arabia_Portrait_(cropped).jpg";
    "Fernando Henrique Cardoso": 1 Swept GREY None false Suit "Fernando_Henrique_Cardoso_(1999).jpg";
    "Fernando de la Rúa": 1 Swept GREY None false Suit "Fernando_de_la_Rúa_con_bastón_y_banda_de_presidente.jpg";
    "Festus Mogae": 4 Short GREY None false Suit "Festus_Mogae_2009-06-23.jpg";
    "Fidel Castro": 1 Short GREY Full false Uniform "Fidel_Castro_Montreal_1959_1.jpg";
    "France-Albert René": 1 Swept GREY None false Suit "France_Albert-René.png";
    "Francisco Flores": 2 Short BLACK None false Suit "President_Francisco_Flores_El_Salvador1_(cropped)(2).jpg";
    "Frederick Chiluba": 4 Short BLACK Full false Suit "Frederick_Chiluba_on_February_3,_1994_(cropped).jpg";
    "Gerhard Schröder": 0 Short BROWN None false Suit "Герхард_Шредер_(05-12-2019)_(cropped).jpg";
    "Glafcos Clerides": 1 Receding GREY None false Suit "Glafcos_Clerides,_1993.jpg";
    "Gnassingbé Eyadéma": 5 Short BLACK None false Suit "Gnassingbe_Eyadema_detail1_DF-SC-84-10025.jpg";
    "Goh Chok Tong": 1 Short GREY None true Suit "Goh_Chok_Tong_20080328.jpg";
    "Guilherme Posser da Costa": 3 Short GREY None true Suit "Guilherme_Posser_da_Costa_2018_(cropped).jpg";
    "Guy Verhofstadt": 0 Swept BROWN None true Suit "Guy_Verhofstadt_June_2021_(cropped).jpg";
    "Göran Persson": 0 Receding GREY None true Suit "Kransnedläggning_vid_Olof_Palmes_grav_2026-3_(Göran_Persson_cropped).jpg";
    "Hafez al-Assad": 1 Receding GREY Moustache false Suit "Hafez_al-Assad_official_portrait_(precise_crop)(2).jpg";
    "Hama Amadou": 5 Short BLACK None false Suit "Hama_Amadou,_2001_(cropped).jpg";
    "Haris Silajdžić": 1 Swept BLACK None false Suit "Haris_Silajdžić_1995.jpg";
    "Hassanal Bolkiah": 2 Short BLACK Moustache false Suit "Sultan_Hassanal_Bolkiah_-_53857993945.jpg";
    "Helen Clark": 0 Short BROWN None false Suit "Helen_Clark_official_photo_(cropped).jpg";
    "Heydar Aliyev": 1 Receding GREY None false Suit "Heydar_Aliyev_(crop).jpg";
    "Hosni Mubarak": 2 Swept BLACK None false Suit "Hosni_Mubarak_-_Official_Photo_(cropped).JPG";
    "Hubert Ingraham": 5 Short BLACK None false Suit "Hubert_Ingraham.jpg";
    "Hugo Banzer": 1 Short GREY Moustache false Suit "GralHugoBanzerSuarez.jpg";
    "Hugo Chávez": 3 Short BLACK None false Suit "Hugo_Chávez_official_portrait_(cropped).jpg";
    "Hun Sen": 2 Short BLACK None true Suit "Hun_Sen_July_2019.jpg";
    "Idriss Déby": 5 Short BLACK Moustache true Suit "Idriss_Déby_at_the_White_House_in_2014.jpg";
    "Ilir Meta": 0 Short BROWN None false Suit "President_of_Albania_Ilir_Meta.jpg";
    "Isaias Afwerki": 4 Receding BLACK Moustache false Suit "Isaias_Afewerki_(2026-10-30).jpg";
    "Islam Karimov": 1 Short GREY None false Suit "Islam_karimov_ITN.jpg";
    "Ismaïl Omar Guelleh": 4 Receding BLACK Full false Suit "Ismail_Omar_Guelleh_2018.jpg";
    "Ivan Kostov": 0 Short GREY None true Suit "Ivan_Kostov_2013_05(cropped).jpg";
    "Jamil Mahuad": 1 Swept BROWN None false Suit "Jamil_Mahuad_01_corte.png";
    "Janez Drnovšek": 1 Receding BLACK None false Suit "Janez_Drnovšek_(cropped).jpg";
    "Jean Chrétien": 0 Short GREY None false Suit "Jean_Chrétien_1993.jpg";
    "Jean-Claude Juncker": 0 Swept BROWN None true Suit "Jean-Claude_Juncker_2019.jpg";
    "Jerry Rawlings": 3 Short BLACK Full false Robe "JJ_Rawlings_in_Brussels_1998_(P002554000101,_cropped).jpg";
    "Jerzy Buzek": 0 Short GREY None false Suit "Official_portrait_of_Jerzy_Buzek.jpg";
    "Jiang Zemin": 1 Swept BLACK None true Suit "President_Jiang_Zemin_2002.png";
    "Jigme Singye Wangchuck": 2 Short BLACK None false Robe "Jigme_Singye_Wangchuck_on_November_12,_2025_(cropped).jpg";
    "Joaquim Chissano": 5 Receding BLACK Full false Suit "Joaquim_Chissano_2.jpg";
    "John Howard": 0 Receding GREY None true Suit "Howard_John_BANNER.jpg";
    "Jorge Batlle": 0 Bald GREY None true Suit "Jorge_Batlle.jpg";
    "Joseph Estrada": 2 Swept BLACK Moustache false Collar "Joseph_Estrada_official_presidential_portrait_(restored).jpg";
    "José Eduardo dos Santos": 5 Short BLACK None false Suit "José_Eduardo_dos_Santos_1991.jpg";
    "José María Aznar": 1 Short BLACK Moustache false Suit "Aznar_Kyriakides_2020_(cropped).jpg";
    "Jules Wijdenbosch": 5 Bald BLACK None false Suit "JulesWijdenbosch2017.jpg";
    "Julio María Sanguinetti": 0 Receding GREY None false Suit "Cuadro_oficial_de_Sanguinetti_(cropped).jpg";
    "Keizō Obuchi": 1 Short BLACK None true Suit "Keizo_Obuchi_19980730.jpg";
    "Khamtai Siphandone": 2 Short GREY None false Suit "The_Prime_Minister,_Dr._Manmohan_Singh_meeting_with_the_President_of_Laos,_Mr._Khamtay_Siphandone_at_Vientiane_in_Laos_on_November_29,_2004_(cropped)_(b).jpg";
    "Kim Dae-jung": 1 Swept BLACK None false Suit "Kim_Dae-jung_presidential_portrait.jpg";
    "Kim Jong Il": 1 Swept BLACK None true Collar "Kim_Jong-il_on_August_24,_2011.jpg";
    "King Abdullah II": 1 Short BLACK None false Suit "Abdullah_II_portrait_crop_3_at_10_Downing_Street_June_2025.jpg";
    "King Mohammed VI": 2 Short BLACK None false Suit "Pedro_Sánchez_se_reúne_con_el_rey_de_Marruecos,_Mohamed_VI_(1)_(cropped).jpg";
    "King Mswati III": 4 Receding BLACK Full false Suit "Mswati_III_20261010.jpg";
    "Kjell Magne Bondevik": 0 Short BROWN None true Suit "Kjell_Magne_Bondevik,_Norges_statsminister,_under_presskonferens_vid_Nordiska_radets_session_i_Stockholm.jpg";
    "Krishna Prasad Bhattarai": 2 Cap BLACK None true Suit "Krishna_bhattarai.jpg";
    "Lansana Conté": 5 Short BLACK None false Suit "Lansana_Conté_at_White_House_1988.png";
    "Laurent-Désiré Kabila": 5 Receding BLACK None false Collar "Visit_of_Laurent_Désiré_Kabila,_President_of_the_Democratic_Republic_of_Congo,_to_the_EC_(cropped2).jpg";
    "Leonel Fernández": 3 Curly BLACK Moustache false Suit "Reunión_de_expresidentes_(27782591751)_(cropped).jpg";
    "Leonid Kuchma": 0 Swept FAIR None false Suit "Леоніда_Кучми,_2019,_2_(cropped).jpg";
    "Lionel Jospin": 0 Curly WHITE None true Suit "Lionel_Jospin,_Klaus_Hänsch_1996_(cropped).jpg";
    "Ljubčo Georgievski": 1 Short BLACK Full false Suit "Ljubčo_Georgievski.jpg";
    "Luis González Macchi": 1 Bald GREY Moustache false Suit "Gonzalez_Macchi_2003.jpg";
    "Maaouya Ould Sid'Ahmed Taya": 2 Short BLACK Moustache false Suit "Maaouya_Ould_Sid'Ahmed_Taya_(2005).jpg";
    "Mahathir Mohamad": 2 Receding GREY None true Suit "Mahathir_Mohamad_13112018_(cropped).jpg";
    "Mahendra Chaudhry": 3 Short GREY None false Suit "Mahendra_Chaudhry_2023.jpg";
    "Malam Bacai Sanhá": 5 Receding GREY Full true Suit "Malam_Bacai_Sanhá.jpg";
    "Mart Laar": 0 Swept FAIR Full true Suit "Mart_Laar.png";
    "Massimo D'Alema": 1 Short GREY Moustache false Suit "Massimo_D’Alema_(8812707342)_cropped.jpg";
    "Mathieu Kérékou": 5 Short GREY None true Collar "Mathieu_Kérékou_2006Feb10_(cropped).JPG";
    "Maumoon Abdul Gayoom": 3 Short GREY None true Suit "Maumoon_Abdul_Gayoom_Presidential_Portrait_2000s_(cropped).jpeg";
    "Mekere Morauta": 4 Curly GREY Full false Suit "Mekere_Morauta_2000.jpg";
    "Meles Zenawi": 4 Receding BLACK Full true Suit "Meles_Zenawi_-_World_Economic_Forum_Annual_Meeting_2012.jpg";
    "Miguel Ángel Rodríguez": 1 Receding BROWN None true Suit "Presidential_photo_Miguel_Angel_Rodriguez.jpg";
    "Mikuláš Dzurinda": 0 Short BROWN Moustache false Suit "Микулаш_Дзуринда_(51552804082).jpg";
    "Miloš Zeman": 0 Swept GREY None false Suit "Miloš_Zeman_2022.jpg";
    "Mireya Moscoso": 1 Swept FAIR None false Suit "Mireya_Moscoso_in_2012.jpg";
    "Muammar Gaddafi": 3 Curly BLACK None false Robe "Moamer_el_Gadafi_(cropped).jpg";
    "Mugur Isărescu": 0 Swept GREY None false Suit "Mugur_Isărescu_17_February_2025_(cropped).jpg";
    "Mullah Mohammed Omar": 2 Turban BLACK Full false Robe "Mullah_Omar_in_1993.webp";
    "Navin Ramgoolam": 2 Receding GREY None true Suit "Navin_Ramgoolam,_2025.jpg";
    "Nursultan Nazarbayev": 1 Short BLACK None false Suit "Встреча_с_Нурсултаном_Назарбаевым_(2025-05-29)_3_(cropped).jpg";
    "Olusegun Obasanjo": 5 Cap WHITE None false Robe "Olusegun_Obasanjo_DD-SC-07-14396-cropped.jpg";
    "Omar Bongo": 4 Short BLACK Moustache false Suit "Omar_Bongo,_the_President_of_Gabon_in_Brussels_on_February_20,_1993_(1,_cropped).jpg";
    "Omar al-Bashir": 4 Receding BLACK Moustache true Uniform "Omar_al-Bashir,_12th_AU_Summit,_090202-N-0506A-137_cropped.jpg";
    "P. J. Patterson": 4 Short GREY Full false Suit "PJPatterson.jpg";
    "Paavo Lipponen": 0 Receding GREY None false Suit "Presidentti_Mauno_Koiviston_muistomerkin_paljastustilaisuus_25.11.2023_(53354395787)_(cropped).jpg";
    "Pakalitha Mosisili": 4 Short BLACK Moustache true Suit "Pakalitha_Mosisili_with_Obamas_cropped.jpg";
    "Pasteur Bizimungu": 5 Receding BLACK None true Suit "Pasteur_Bizimungu_1998_(cropped).jpg";
    "Paul Biya": 4 Short BLACK Moustache false Suit "Paul_Biya_in_December_14th,_2022.jpg";
    "Pervez Musharraf": 2 Short BLACK Moustache true Uniform "Pervez_Musharraf_2004_(cropped).jpg";
    "Phan Văn Khải": 1 Short BLACK None true Suit "Phanvankhai.jpg";
    "Pierre Buyoya": 4 Short BLACK None false Suit "Pierre_Buyoya_at_Chatham_House_2013_crop.jpg";
    "Poul Nyrup Rasmussen": 0 Short BROWN None true Suit "Poul_Nyrup_Rasmussen,_Danmarks_tidigare_statsminister,_numera_EU-parlamentariker,_talar_vid_Nordiska_radets_session_i_Stockholm.jpg";
    "René Préval": 4 Receding GREY Full false Suit "Rene_Preval.jpg";
    "Rinchinnyamyn Amarjargal": 1 Short BLACK None true Suit "Монгол_улсын_21_дэх_ерөнхий_сайд,_Бэлтгэл_ахмад_Р.Амаржаргал.jpg";
    "Robert Guéï": 5 Short BLACK None false Suit "Robert_Guéï.jpg";
    "Robert Mugabe": 5 Short BLACK Moustache true Suit "Robert_Mugabe_Official_Portrait_(4x5_cropped).jpg";
    "Saddam Hussein": 2 Short BLACK Moustache false Uniform "Saddam_Hussein_1979.jpg";
    "Said Musa": 2 Swept WHITE None true Suit "Said_Musa_2007.jpg";
    "Sam Nujoma": 5 Short GREY Full true Suit "Sam_Nujoma_(2004)_cropped.jpg";
    "Saparmurat Niyazov": 1 Swept BLACK None false Suit "Nyyazov_in_February_1998.jpg";
    "Selim Hoss": 1 Receding GREY None true Suit "Salim_el-Hoss_Axis_for_Peace_2005-11-17.jpg";
    "Sheikh Hamad bin Isa Al Khalifa": 2 Cloth BLACK Moustache false Robe "Bilateral_Meeting_with_King_Hamad_bin_Isa_Al_Khalifa_-_54551307222_(cropped).jpg";
    "Sheikh Hamad bin Khalifa Al Thani": 2 Cloth BLACK Moustache false Robe "Hamad_bin_Khalifa_Al_Thani_Senate_of_Poland.jpg";
    "Sheikh Hasina": 2 Scarf BLACK None true Robe "Sheikh_Hasina_meets_Editors'_Guild_Bangladesh_and_Journalists'_Union_Ganabhaban_2024-01-03_(PID-0011626)_(cropped).jpg";
    "Sheikh Jaber al-Ahmad Al Sabah": 2 Cloth BLACK Full false Robe "حضرة_صاحب_السمو_الشيخ_جابر_الأحمد_الصباح_أمير_دولة_الكويت_(cropped).jpg";
    "Sheikh Zayed bin Sultan Al Nahyan": 3 Cloth BLACK Full false Robe "Sheikh_Zayed_with_King_Faisal,_1974_(cropped).jpg";
    "Slobodan Milošević": 0 Swept WHITE None false Suit "Stevan_Kragujević,_Slobodan_Milošević,_portret.jpg";
    "Sultan Qaboos bin Said": 2 Turban GREY Full false Robe "Official_portrait_of_Sultan_Qaboos_bin_Said_(cropped).jpg";
    "Sérgio Vieira de Mello": 1 Swept GREY None false Suit "Sérgio_Vieira_de_Mello.jpg";
    "Taufa'ahau Tupou IV": 3 Short WHITE None false Suit "Tāufaʻāhau_Tupou_IV_-_ETH-Bibliothek_Com_LC1500-0777-001.tif";
    "Teodoro Obiang Nguema Mbasogo": 4 Short BLACK None true Suit "2026_Teodoro_Obiang_(cropped).jpg";
    "Thabo Mbeki": 4 Short GREY Full false Suit "Thabo_Mbeki,_August_2023.jpg";
    "Than Shwe": 2 Short BLACK None true Uniform "Than_Shwe_2010-10-11_(cropped).jpg";
    "Tony Blair": 0 Short BROWN None false Suit "Tony_Blair_(2010).jpg";
    "Tuila'epa Sa'ilele Malielegaoi": 3 Swept GREY None false Suit "Tuilaepa_Aiono_Sailele_Malielegaoi_2018.jpg";
    "Viktor Klima": 1 Swept GREY None false Suit "Viktor_Klima_(cropped_1).jpg";
    "Viktor Orbán": 0 Short BLACK None false Suit "Viktor_Orbán_8_de_Febrero_(3x4_cropped).jpg";
    "Vincent Siew": 1 Short BLACK None true Suit "Vincent_Siew_(chopped).jpg";
    "Vladimir Putin": 0 Receding FAIR None false Suit "Vladimir_Putin_(2026_02_23)_(3x4_cropped;_Rule_of_thirds).jpg";
    "Wim Kok": 0 Curly GREY None false Suit "Wim_Kok_1994.jpg";
    "Yahya Jammeh": 5 Cap BLACK None false Robe "Yahya_Jammeh.jpg";
    "Yoweri Museveni": 5 Bald BLACK None false Suit "Museveni_July_2012_(3x4_cropped).jpg";
    "Zine El Abidine Ben Ali": 2 Swept BLACK None false Suit "Zine_El_Abidine_Ben_Ali_(cropped).jpg";
    "Zlatko Mateša": 0 Receding GREY Full true Suit "Zlatko_Mateša_1996.jpg";
    "Álvaro Arzú": 1 Receding GREY Moustache false Suit "Foto_oficial_de_Presidente_Álvaro_Arzú.jpg";
};
