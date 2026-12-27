//! 模块自我声明：职位、配置字段、prompt 模板和 env 键。

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleRole {
    Trigger,
    Actuator,
    Llm,
    Asr,
    Tts,
    Runtime,
    Platform,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigField {
    pub path: &'static str,
    pub title: &'static str,
    pub hint: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PromptTemplate {
    pub id: &'static str,
    pub text: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvKey {
    pub name: &'static str,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleDecl {
    pub id: &'static str,
    pub role: ModuleRole,
    pub fields: &'static [ConfigField],
    pub prompts: &'static [PromptTemplate],
    pub env_keys: &'static [EnvKey],
}

impl ModuleDecl {
    pub const fn new(id: &'static str, role: ModuleRole) -> Self {
        Self {
            id,
            role,
            fields: &[],
            prompts: &[],
            env_keys: &[],
        }
    }

    pub const fn with_fields(mut self, fields: &'static [ConfigField]) -> Self {
        self.fields = fields;
        self
    }

    pub const fn with_prompts(mut self, prompts: &'static [PromptTemplate]) -> Self {
        self.prompts = prompts;
        self
    }

    pub const fn with_env_keys(mut self, env_keys: &'static [EnvKey]) -> Self {
        self.env_keys = env_keys;
        self
    }
}
