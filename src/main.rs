#[macro_use] extern crate rocket;

use rocket::serde::json::Json;
use rocket::serde::{Serialize, Deserialize};
use rocket::form::Form;
use rocket_dyn_templates::{Template, context}; 
use sea_orm::*; // pastki chiziq bilan!
use chrono::Utc;

// =========================================================================
// POST MODELI
// =========================================================================
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "posts")]
#[serde(crate = "rocket::serde")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub category: String,
    pub title: String,
    pub desc: String,
    pub create: String,
    pub name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

// HTML Formadan keladigan ma'lumotlarni tutib olish uchun struktura
#[derive(FromForm)]
struct NewPostForm {
    category: String,
    title: String,
    desc: String,
    name: String,
}

// =========================================================================
// ADMIN PANEL ENDPOINTS (HTML render va Form POST)
// =========================================================================

// 1. Admin panel sahifasini ko'rsatish (GET /admin)
#[get("/admin")]
async fn admin_panel(db: &rocket::State<DatabaseConnection>) -> Result<Template, String> {
    let db = db.inner();
    
    // Bazadagi hamma postlarni ID bo'yicha teskari tartibda olamiz (Eng yangisi tepada)
    let posts = Entity::find()
        .order_by_desc(Column::Id)
        .all(db)
        .await
        .map_err(|e| e.to_string())?;

    // HTML shablonga postlar ro'yxatini uzatamiz
    Ok(Template::render("admin", context! { posts: posts }))
}

// 2. HTML Formadan yuborilgan ma'lumotni bazaga saqlash (POST /admin/add)
#[post("/admin/add", data = "<form_data>")]
async fn add_post_via_form(
    db: &rocket::State<DatabaseConnection>, 
    form_data: Form<NewPostForm>
) -> Result<rocket::response::Redirect, String> {
    let db = db.inner();
    let data = form_data.into_inner();

    let new_post = ActiveModel {
        category: Set(data.category),
        title: Set(data.title),
        desc: Set(data.desc),
        create: Set(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()),
        name: Set(data.name),
        ..Default::default()
    };

    // Bazaga qo'shamiz
    new_post.insert(db).await.map_err(|e| e.to_string())?;

    // Ma'lumot qo'shilgach, yana admin panel sahifasiga qaytarib yuboramiz (Redirect)
    Ok(rocket::response::Redirect::to(uri!(admin_panel)))
}

// JSON API (avvalgi darsdagi kabi, xohlasangiz turaveradi)
#[get("/posts")]
async fn get_all_posts(db: &rocket::State<DatabaseConnection>) -> Result<Json<Vec<Model>>, String> {
    let posts = Entity::find().all(db.inner()).await.map_err(|e| e.to_string())?;
    Ok(Json(posts))
}

// =========================================================================
// MAIN
// =========================================================================
#[launch]
async fn rocket() -> _ {
    //let db_url = "sqlite::memory:";     //  bu bilan malumotlar vaqtincha saqlanib turadi 
    let db_url = "sqlite://blog.db?mode=rwc";
    let db = Database::connect(db_url).await.expect("Baza ulanmadi");

    // Jadval yaratish
    let db_backend = db.get_database_backend();
    let schema = Schema::new(db_backend);
    let create_table_op = db_backend.build(&schema.create_table_from_entity(Entity));
    db.execute(create_table_op).await.expect("Jadval xatosi");

    rocket::build()
        .manage(db)
        .attach(Template::fairing()) // HTML shablon tizimini serverga ulaymiz
        .mount("/", routes![admin_panel, add_post_via_form])
        .mount("/api", routes![get_all_posts])
}




//   API json holati 

// #[macro_use] extern crate rocket;

// //  Rocket-ning JSON modulini olib kiramiz
// use rocket::serde::json::Json;
// use rocket::serde::Serialize;

// //  Klientga qaytarmoqchi bo'lgan JSON strukturamiz (Model)
// // #[derive(Serialize)] makrosi bu strukturani avtomatik JSON-ga o'girib beradi
// #[derive(Serialize)]
// struct UserResponse {
//     status: String,
//     message: String,
//     name: String,
// }

// #[derive(Serialize)]
// struct ApiStatus {
//     success: bool,
//     message: &'static str,
// }

// //  GET /hello/<name> -> Endi JSON qaytaradi!
// #[get("/hello/<name>")]
// fn hello(name: &str) -> Json<UserResponse> {
//     let response = UserResponse {
//         status: "success".to_string(),
//         message: format!("Salom, {}!", name),
//         name: name.to_string(),
//     };
    
//     Json(response) // Ma'lumotni Json() ichiga o'rab qaytaramiz
// }

// //  GET /index1 -> Bu ham JSON qaytaradi
// #[get("/index1")]
// fn index1() -> Json<ApiStatus> {
//     Json(ApiStatus {
//         success: true,
//         message: "API muvaffaqiyatli ishlamoqda!",
//     })
// }

// #[get("/")]
// fn index() -> &'static str {
//     "Rocket server muvaffaqiyatli ishlamoqda! JSON uchun /index1 yoki /hello/ali manzillariga kiring."
// }

// #[launch]
// fn rocket() -> _ {
//     rocket::build()
//         .mount("/", routes![index, hello, index1])
// }



//   Oddiy matn korinishida response qaytarishi 

// //  Rocket frameworkining kerakli makroslarini loyihaga olib kiramiz
// #[macro_use] extern crate rocket;

// //  Biz yozgan o'sha oddiy GET metodi (Handler)
// #[get("/hello/<name>")]
// fn hello(name: &str) -> String {
//     format!("Salom, {}!", name)
// }

// //  Yana bitta bosh sahifa uchun GET metodi
// #[get("/")]
// fn index() -> &'static str {
//     "Rocket server muvaffaqiyatli ishlamoqda!"
// }

// #[get("/index1")]
// fn index1() -> &'static str {
//     "API  muvaffaqiyatli ishlamoqda!"
// }


// //  Dasturning asosiy ishga tushish nuqtasi (Main funksiya)
// #[launch]
// fn rocket() -> _ {
//     // Serverni quramiz (ignite qilamiz) va marshrutlarni (routes) ro'yxatdan o'tkazamiz
//     rocket::build()
//         .mount("/", routes![index, hello, index1]) // Metodlarni shu yerda serverga ulaymiz
// }