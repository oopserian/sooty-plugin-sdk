// SOOTY · Copyright (c) 2026 Erian (oopserian) · MIT 许可证，见 LICENSE
use sooty_plugin_sdk::*;

struct SizeTags;

impl Plugin for SizeTags {
    fn run_command(command: &str, assets: Vec<Asset>) -> Result<CommandResult, String> {
        if command != "tag-big" {
            return Err(format!("未知命令 {command}"));
        }
        let patches: Vec<AssetPatch> = assets
            .iter()
            .filter(|a| a.size > 10 * 1024 * 1024 && !a.tags.iter().any(|t| t == "大文件"))
            .map(|a| patch(&a.id).add_tag("大文件"))
            .collect();
        let message = format!("标出了 {} 个大文件", patches.len());
        Ok(CommandResult::patches(patches, message))
    }
}

register_plugin!(SizeTags);
