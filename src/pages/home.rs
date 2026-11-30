use topcoat::{
    Result,
    router::page,
    view::{View, view},
};

#[page("/")]
pub async fn home() -> Result<impl View> {
    Ok(view! { <p>"TODO dashboard"</p> })
}
