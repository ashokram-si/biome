use std::str::FromStr;

use biome_analyze::{
    Ast, FixKind, Rule, RuleDiagnostic, RuleSource, context::RuleContext, declare_lint_rule,
};
use biome_aria_metadata::AriaAttribute;
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_html_syntax::{AnyHtmlAttribute, AnyVueDirective, HtmlSyntaxToken};
use biome_rowan::{AstNode, BatchMutationExt};
use biome_rule_options::use_valid_aria_props::UseValidAriaPropsOptions;
use biome_string_case::StrLikeExtension;

use crate::HtmlRuleAction;

declare_lint_rule! {
    /// Disallow unknown `aria-*` attributes.
    ///
    /// ARIA (Accessible Rich Internet Applications) attributes describe an element to assistive
    /// technologies. Browsers ignore misspelled or unknown ARIA attributes, so users may not
    /// receive the intended name, state, or other accessibility information.
    ///
    /// When the name is a small typo of one valid ARIA attribute, the diagnostic suggests this
    /// attribute and the unsafe fix renames the attribute to it. A typo is small when it needs
    /// two edits at most, and one edit at most for every three characters after `aria-`, where
    /// an edit inserts, removes or replaces a character, or swaps two adjacent characters.
    /// Otherwise, the unsafe fix removes the attribute: for example, when two attributes are
    /// about as close, when the closest attribute is deprecated, or when the element already
    /// has it.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```html,expect_diagnostic
    /// <input type="text" aria-labell="" />
    /// ```
    ///
    /// ```html,expect_diagnostic
    /// <input type="text" aria-labeledby="name-label" />
    /// ```
    ///
    /// ```html,expect_diagnostic
    /// <div aria-lorem="foobar"></div>
    /// ```
    ///
    /// ### Valid
    ///
    /// ```html
    /// <input type="text" aria-label="Enter your name" />
    /// <div aria-hidden="true"></div>
    /// ```
    ///
    /// ## Accessibility guidelines
    /// - [WCAG 4.1.2](https://www.w3.org/WAI/WCAG21/Understanding/name-role-value)
    pub UseValidAriaProps {
        version: "2.5.0",
        name: "useValidAriaProps",
        language: "html",
        sources: &[RuleSource::EslintJsxA11y("aria-props").inspired()],
        recommended: true,
        severity: Severity::Error,
        fix_kind: FixKind::Unsafe,
    }
}

impl Rule for UseValidAriaProps {
    type Query = Ast<AnyHtmlAttribute>;
    /// The valid ARIA attribute that the name most likely misspells.
    type State = Option<AriaAttribute>;
    type Signals = Option<Self::State>;
    type Options = UseValidAriaPropsOptions;

    fn run(ctx: &RuleContext<Self>) -> Option<Self::State> {
        let attr = ctx.query();
        let name = attribute_name_token(attr)?;
        let name_lower = name.text_trimmed().to_ascii_lowercase_cow();
        if !name_lower.starts_with("aria-") || AriaAttribute::from_str(&name_lower).is_ok() {
            return None;
        }
        // A rename to an attribute that the element already has would repeat it.
        let suggestion = AriaAttribute::closest_to(&name_lower)
            .filter(|suggestion| !has_sibling_attribute(attr, suggestion.as_str()));
        Some(suggestion)
    }

    fn diagnostic(ctx: &RuleContext<Self>, suggestion: &Self::State) -> Option<RuleDiagnostic> {
        let attr = ctx.query();
        let name = attribute_name_token(attr)?;
        let diagnostic = RuleDiagnostic::new(
            rule_category!(),
            attr.range(),
            markup! {
                "The element contains an invalid ARIA attribute."
            },
        )
        .detail(
            attr.range(),
            markup! {
                <Emphasis>{name.text_trimmed()}</Emphasis>" is not a valid ARIA attribute."
            },
        );
        Some(match suggestion {
            Some(suggestion) => diagnostic.note(markup! {
                "Did you mean "<Emphasis>{suggestion.as_str()}</Emphasis>"?"
            }),
            None => diagnostic,
        })
    }

    fn action(ctx: &RuleContext<Self>, suggestion: &Self::State) -> Option<HtmlRuleAction> {
        let attr = ctx.query();
        let mut mutation = ctx.root().begin();
        if let Some(suggestion) = suggestion {
            let name = attribute_name_token(attr)?;
            let new_name = HtmlSyntaxToken::new_detached(name.kind(), suggestion.as_str(), [], []);
            mutation.replace_token_transfer_trivia(name, new_name);
            return Some(HtmlRuleAction::new(
                ctx.metadata().action_category(ctx.category(), ctx.group()),
                ctx.metadata().applicability(),
                markup! { "Rename the attribute to "<Emphasis>{suggestion.as_str()}</Emphasis>"." }
                    .to_owned(),
                mutation,
            ));
        }
        mutation.remove_node(attr.clone());
        Some(HtmlRuleAction::new(
            ctx.metadata().action_category(ctx.category(), ctx.group()),
            ctx.metadata().applicability(),
            markup! { "Remove the invalid "<Emphasis>"aria-*"</Emphasis>" attribute.
                Check the list of all "<Hyperlink href="https://developer.mozilla.org/en-US/docs/web/Accessibility/ARIA/Attributes#aria_attribute_types">"valid"</Hyperlink>" aria-* attributes." }
                .to_owned(),
            mutation,
        ))
    }
}

/// Returns the token of the attribute's name: the name of an HTML attribute, or the static
/// argument of a Vue binding.
fn attribute_name_token(attr: &AnyHtmlAttribute) -> Option<HtmlSyntaxToken> {
    match attr {
        AnyHtmlAttribute::HtmlAttribute(a) => a.name().ok()?.value_token().ok(),
        AnyHtmlAttribute::AnyVueDirective(vue) => match vue {
            AnyVueDirective::VueVBindShorthandDirective(d) => d
                .arg()
                .ok()?
                .arg()?
                .as_vue_static_argument()?
                .name_token()
                .ok(),
            AnyVueDirective::VueDirective(d) => {
                if !d.is_binding() {
                    return None;
                }
                d.arg()?
                    .arg()?
                    .as_vue_static_argument()?
                    .name_token()
                    .ok()
            }
            _ => None,
        },
        _ => None,
    }
}

/// Returns whether another attribute of the element that has `attr` is named `name`, in any
/// ASCII case.
fn has_sibling_attribute(attr: &AnyHtmlAttribute, name: &str) -> bool {
    attr.syntax().parent().is_some_and(|attributes| {
        attributes
            .children()
            .filter_map(AnyHtmlAttribute::cast)
            .filter(|sibling| sibling != attr)
            .filter_map(|sibling| attribute_name_token(&sibling))
            .any(|sibling_name| sibling_name.text_trimmed().eq_ignore_ascii_case(name))
    })
}
