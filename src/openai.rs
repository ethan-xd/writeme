use crate::config;
use openai_api_rust::chat::*;
use openai_api_rust::*;

pub fn get_completion(system_prompt: String, user_prompt: String) -> Result<String, Error> {
    let config = config::get_config();

    let auth = Auth::new(config.api_key.as_str());

    let openai = OpenAI::new(auth, "https://api.openai.com/v1/");

    let chat_body = ChatBody {
        model: config.model,
        max_tokens: Default::default(),
        temperature: Default::default(),
        top_p: Default::default(),
        n: Default::default(),
        stream: Some(false),
        stop: None,
        presence_penalty: None,
        frequency_penalty: None,
        logit_bias: None,
        user: None,
        messages: vec![
            Message {
                role: Role::System,
                content: system_prompt,
            },
            Message {
                role: Role::User,
                content: user_prompt,
            },
        ],
    };

    let completion = match openai.chat_completion_create(&chat_body) {
        Ok(completion) => completion,
        Err(e) => return Err(e),
    };

    let choice = &completion.choices;

    Ok(choice[0].message.as_ref().unwrap().content.clone())
}
