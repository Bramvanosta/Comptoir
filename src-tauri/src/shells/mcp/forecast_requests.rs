//! The deletions and the removals of the forecast (CPT-27.34), each named after its command and
//! asked as a request to validate through the path of every deletion (`deletion_asked`): checked
//! by the rules of its operation in a unit that keeps nothing, refused now as its command refuses
//! it, or kept waiting in Activité until a person accepts it, which runs it, or refuses it
//! (Q-209). A change removed from a charge or a scenario is asked by its own identifier, under a
//! kind of its own (`forecast-charge-change`, `forecast-scenario-change`); a loan and an aid share
//! the kind of the financing, so each tool first refuses the other as its command does. And the
//! export of the forecast, the workbook or the dossier written in Téléchargements under the name
//! the sheet offers (choice 25 of "The choices of the tickets of M4").

use std::path::{Path, PathBuf};

use comptoir_forecast::{
    CHARGE_OBJECT_KIND, FINANCING_OBJECT_KIND, FinancingKindKey, INVESTMENT_OBJECT_KIND,
    SALE_OBJECT_KIND, SCENARIO_OBJECT_KIND, STAFF_MEMBER_OBJECT_KIND,
};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::Deserialize;
use uuid::Uuid;

use super::answers::{IdInput, answer_of, input_of, input_schema_of, refused};
use super::server::ComptoirMcp;
use crate::commands::{
    FORECAST_CHARGE_CHANGE_KIND, FORECAST_SCENARIO_CHANGE_KIND, export_forecast_dossier_inner,
    export_forecast_workbook_inner, financing_of_the_kind_inner, read_forecast_export_inner,
};
use crate::contract::{
    ErrorDto, ForecastDossierChoice, ForecastExportChoice, ForecastExported, ForecastPageKey,
    ForecastPartKey, present,
};
use crate::export::{ExportDialogs, ExportSaid, SavedFile};

/// What the description of every tool of a deletion of the forecast says after what it would
/// delete, the same for each.
macro_rules! asked_not_done {
    () => {
        " Changes nothing now: it leaves a request to validate, which waits in Activit\u{E9} until a person accepts it, which deletes it, or refuses it. A deletion the rules refuse is refused now, with the kind and the data its command gives, and nothing is asked. Answers `requestId`, `state` (`waiting`), `said`, the sentence of the application saying a person validates it in Activit\u{E9}, and `request`, what the person will be asked: the request as Activit\u{E9} lists it. The request is kept in the change journal with your name."
    };
}

/// Which file of the forecast is written.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ExportedFile {
    Workbook,
    Dossier,
}

/// The file of the forecast to write in Téléchargements, with what it holds.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ExportInput {
    /// `workbook`, the Excel workbook, or `dossier`, the PDF dossier.
    pub file: ExportedFile,
    /// The sheets of the workbook, in any order; left out, those the sheet "Exporter" checks:
    /// every one but `full_costs`. Refused for the dossier.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<ForecastPartKey>")]
    pub parts: Option<Vec<ForecastPartKey>>,
    /// The pages of the dossier, in any order; left out, those the sheet checks: every one.
    /// Refused for the workbook.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<ForecastPageKey>")]
    pub pages: Option<Vec<ForecastPageKey>>,
    /// The scenarios set beside the base, by the identifiers `list_scenarios` gives; left out,
    /// every scenario, as the sheet checks them; `[]` for the base alone.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<String>")]
    pub scenarios: Option<Vec<Uuid>>,
}

/// Where the assistant writes a file of the forecast: the folder Téléchargements of the person,
/// `Downloads` in their home, under the name the save dialog would offer, or the next name free
/// (`… (2).pdf`) so that a file already there is never replaced; nothing to say once it is
/// written, the tool answers it.
struct IntoTheDownloads {
    folder: PathBuf,
}

/// The name of the file in the folder that is not taken: the name offered, or that name followed
/// by ` (2)`, ` (3)` and so on before its extension.
fn free_name(folder: &Path, suggested: &str) -> PathBuf {
    let offered = folder.join(suggested);
    if !offered.exists() {
        return offered;
    }
    let (stem, extension) = match suggested.rsplit_once('.') {
        Some((stem, extension)) => (stem, format!(".{extension}")),
        None => (suggested, String::new()),
    };
    (2..)
        .map(|count| folder.join(format!("{stem} ({count}){extension}")))
        .find(|path| !path.exists())
        .unwrap_or(offered)
}

impl ExportDialogs for IntoTheDownloads {
    async fn ask_destination(&self, _file: &SavedFile, suggested: &str) -> Option<PathBuf> {
        // A home without its folder of downloads has it made; a failure is said by the writing.
        let _ = std::fs::create_dir_all(&self.folder);
        Some(free_name(&self.folder, suggested))
    }

    fn say(&self, _file: &SavedFile, _said: &ExportSaid) {}
}

/// The folder Téléchargements of the person: `Downloads` in their home.
fn downloads() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(|home| PathBuf::from(home).join("Downloads"))
}

impl ComptoirMcp {
    /// The router of the deletions and the export of the forecast.
    pub(super) fn forecast_request_tools() -> ToolRouter<Self> {
        Self::forecast_request_router()
    }

    /// The deletion of a loan or of an aid as a request, the other kind refused
    /// `unknown_financing` first, as its command refuses it.
    async fn financing_deletion_asked(
        &self,
        arguments: JsonObject,
        kind: FinancingKindKey,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments.clone()) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let checked: Result<(), ErrorDto> = assistant_forecast_ports!(self, |ports| {
            financing_of_the_kind_inner(&ports, input.id, kind).await
        });
        if let Err(refusal) = checked {
            return refused(&refusal);
        }
        self.deletion_asked(arguments, FINANCING_OBJECT_KIND).await
    }

    /// The workbook or the dossier written in Téléchargements, what it holds given or as the sheet
    /// checks it.
    async fn exported(&self, input: ExportInput) -> Result<ForecastExported, ErrorDto> {
        let Some(folder) = downloads() else {
            return Ok(ForecastExported::Failed {
                reason: "Le dossier T\u{E9}l\u{E9}chargements est introuvable : le dossier \
                         personnel n'est pas connu (HOME n'est pas d\u{E9}fini). Aucun fichier \
                         n'a \u{E9}t\u{E9} \u{E9}crit."
                    .to_string(),
            });
        };
        let dialogs = IntoTheDownloads { folder };
        assistant_forecast_ports!(self, |ports| {
            async {
                let offered = read_forecast_export_inner(&ports).await?;
                let scenarios: Vec<Option<String>> = match input.scenarios {
                    Some(chosen) => std::iter::once(None)
                        .chain(chosen.iter().map(|id| Some(id.to_string())))
                        .collect(),
                    None => (offered.scenarios.iter())
                        .filter(|scenario| scenario.checked)
                        .map(|scenario| scenario.id.clone())
                        .collect(),
                };
                match input.file {
                    ExportedFile::Workbook => {
                        if input.pages.is_some() {
                            return Err(ErrorDto::invalid_input(
                                "pages",
                                "the workbook takes parts, not pages",
                            ));
                        }
                        let parts = input.parts.unwrap_or_else(|| {
                            (offered.parts.iter())
                                .filter(|part| part.checked)
                                .map(|part| part.key)
                                .collect()
                        });
                        let choice = ForecastExportChoice { parts, scenarios };
                        export_forecast_workbook_inner(&ports, &dialogs, &choice).await
                    }
                    ExportedFile::Dossier => {
                        if input.parts.is_some() {
                            return Err(ErrorDto::invalid_input(
                                "parts",
                                "the dossier takes pages, not parts",
                            ));
                        }
                        let pages = input.pages.unwrap_or_else(|| {
                            (offered.pages.iter())
                                .filter(|page| page.checked)
                                .map(|page| page.key)
                                .collect()
                        });
                        let choice = ForecastDossierChoice { pages, scenarios };
                        export_forecast_dossier_inner(&ports, &dialogs, &choice).await
                    }
                }
            }
            .await
        })
    }
}

#[tool_router(router = forecast_request_router)]
impl ComptoirMcp {
    /// `ask_request_inner` of the deletion of a sale of the forecast.
    #[tool(
        name = "delete_forecast_sale",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a sale of the forecast",
        description = concat!("Asks a person to delete a sale of the forecast (`id`, as `list_forecast_sales` gives it); a scenario that changes one of its values keeps the change, which no longer counts.", asked_not_done!()),
        annotations(
            title = "Ask to delete a sale of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_forecast_sale(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, SALE_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of a charge of the forecast.
    #[tool(
        name = "delete_forecast_charge",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a charge of the forecast",
        description = concat!("Asks a person to delete a charge of the forecast (`id`, as `list_forecast_charges` gives it), with its dated changes.", asked_not_done!()),
        annotations(
            title = "Ask to delete a charge of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_forecast_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, CHARGE_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the removal of a dated change of a charge.
    #[tool(
        name = "remove_charge_change",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a dated change of a charge",
        description = concat!("Asks a person to remove a dated change of a charge of each month (`id`, the identifier of the change as `read_forecast_charge` gives it); the charge keeps its other amounts.", asked_not_done!()),
        annotations(
            title = "Ask to remove a dated change of a charge",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_charge_change(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, FORECAST_CHARGE_CHANGE_KIND)
            .await
    }

    /// `ask_request_inner` of the deletion of a person of the staff.
    #[tool(
        name = "delete_staff_member",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a person of the staff",
        description = concat!("Asks a person to delete a person of the staff of the forecast (`id`, as `list_forecast_charges` gives it).", asked_not_done!()),
        annotations(
            title = "Ask to delete a person of the staff",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_staff_member(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, STAFF_MEMBER_OBJECT_KIND)
            .await
    }

    /// `ask_request_inner` of the deletion of an investment.
    #[tool(
        name = "delete_investment",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete an investment of the forecast",
        description = concat!("Asks a person to delete an investment of the forecast (`id`, as `list_investments` gives it).", asked_not_done!()),
        annotations(
            title = "Ask to delete an investment of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_investment(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, INVESTMENT_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of a loan.
    #[tool(
        name = "delete_loan",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a loan of the forecast",
        description = concat!("Asks a person to delete a loan of the forecast (`id`, as `read_financing` gives it); an aid is refused `unknown_financing`, `delete_aid` asks it.", asked_not_done!()),
        annotations(
            title = "Ask to delete a loan of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_loan(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.financing_deletion_asked(arguments, FinancingKindKey::Loan)
            .await
    }

    /// `ask_request_inner` of the deletion of an aid.
    #[tool(
        name = "delete_aid",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete an aid of the forecast",
        description = concat!("Asks a person to delete an aid of the forecast (`id`, as `read_financing` gives it); a loan is refused `unknown_financing`, `delete_loan` asks it.", asked_not_done!()),
        annotations(
            title = "Ask to delete an aid of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_aid(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.financing_deletion_asked(arguments, FinancingKindKey::Aid)
            .await
    }

    /// `ask_request_inner` of the deletion of a scenario.
    #[tool(
        name = "delete_scenario",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a scenario",
        description = concat!("Asks a person to delete a scenario of the forecast (`id`, as `list_scenarios` gives it), with its changes; the base stays as it is.", asked_not_done!()),
        annotations(
            title = "Ask to delete a scenario",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_scenario(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, SCENARIO_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the removal of a change of a scenario.
    #[tool(
        name = "remove_scenario_change",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a change of a scenario",
        description = concat!("Asks a person to remove a change of a scenario (`id`, the identifier of the change as `read_scenario` gives it); the scenario keeps its other changes.", asked_not_done!()),
        annotations(
            title = "Ask to remove a change of a scenario",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_scenario_change(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, FORECAST_SCENARIO_CHANGE_KIND)
            .await
    }

    /// `export_forecast_workbook_inner` or `export_forecast_dossier_inner` into Téléchargements.
    #[tool(
        name = "export_forecast",
        input_schema = input_schema_of::<ExportInput>(),
        title = "Export the forecast",
        description = "Writes the Excel workbook (`file` `workbook`) or the PDF dossier (`dossier`) of the forecast in the folder T\u{E9}l\u{E9}chargements of the person, as the sheet \"Exporter\" of Pr\u{E9}visionnel writes it: its sheets (`parts`) or its pages (`pages`) and the scenarios beside the base (`scenarios`), each left out as the sheet checks it. The file is named as the sheet offers it (`Dossier pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.pdf`), or followed by ` (2)` when that name is taken: a file there is never replaced. Writes nothing in the data and nothing in the journal. Answers `{\"outcome\": \"written\", \"file\"}`, the path of the file, which the person opens, or `{\"outcome\": \"failed\", \"reason\"}`, a sentence for the person; the dossier gives no presentation of its own: what `change_forecast` kept, or the sentence the dossier writes without one.",
        annotations(
            title = "Export the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn export_forecast(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ExportInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(self.exported(input).await)
    }
}
