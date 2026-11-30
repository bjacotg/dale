use topcoat::{
    Result,
    context::Cx,
    router::{
        content::Form,
        error::{RouterErrorExt, SeeOther, bad_request, see_other},
        page, path_param, route,
    },
    view::{View, view},
};

use crate::{
    db,
    models::friend::{Friend, FriendInput},
};

path_param!(friend_id: u64);

#[page("/friend/{friend_id}")]
pub async fn show(cx: &Cx) -> Result<impl View> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let friend = Friend::find_by_id(&mut db::from_cx(cx), *friend_id)
        .await?
        .ok_or_not_found()?;

    Ok(view! { <p>(friend.full_name())</p> })
}

#[route(POST "/add_friend")]
pub async fn create(cx: &Cx, Form(input): Form<FriendInput>) -> Result<SeeOther> {
    let validated = input.validate().map_err(bad_request)?;
    let friend = Friend::insert(&mut db::from_cx(cx), validated).await?;

    Ok(see_other(format!("/friend/{}", friend.id)))
}
