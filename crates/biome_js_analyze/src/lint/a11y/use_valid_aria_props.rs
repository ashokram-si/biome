use std::str::FromStr;

use crate::JsRuleAction;
use biome_analyze::context::RuleContext;
use biome_analyze::{Ast, FixKind, Rule, RuleDiagnostic, RuleSource, declare_lint_rule};
use biome_aria_metadata::AriaAttribute;
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_js_syntax::jsx_ext::AnyJsxElement;
use biome_js_syntax::{JsSyntaxToken, JsxAttribute};
use biome_rowan::{AstNode, AstNodeList, BatchMutationExt};
use biome_rule_options::use_valid_aria_props::UseValidAriaPropsOptions;

declare_lint_rule! {
    /// Disallow unknown `aria-*` attributes.
    ///
    /// ARIA (Accessible Rich Internet Applications) attributes describe an element to assistive
    /// technologies. Browsers ignore misspelled or unknown ARIA attributes, so users may not
    /// receive the element's intended name, state, or other accessibility information.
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
    /// ```jsx, expect_diagnostic
    /// <input className="" aria-labell="" />
    /// ```
    ///
    /// ```jsx,expect_diagnostic
    /// <input aria-labeledby="name-label" />
    /// ```
    ///
    /// ```jsx,expect_diagnostic
    /// <div aria-lorem="foobar" />;
    /// ```
    ///
    /// ### Valid
    ///
    /// ```jsx
    /// <input aria-label="Search" />
    /// ```
    ///
    /// ## Accessibility guidelines
    /// - [WCAG 4.1.2](https://www.w3.org/WAI/WCAG21/Understanding/name-role-value)
    pub UseValidAriaProps {
        version: "1.0.0",
        name: "useValidAriaProps",
        language: "jsx",
        sources: &[
            RuleSource::EslintJsxA11y("aria-props").same(),
            RuleSource::EslintAstro("jsx-a11y/aria-props").same(),
        ],
        recommended: true,
        severity: Severity::Error,
        fix_kind: FixKind::Unsafe,
    }
}

impl Rule for UseValidAriaProps {
    type Query = Ast<AnyJsxElement>;
    type State = InvalidAriaAttribute;
    type Signals = Box<[Self::State]>;
    type Options = UseValidAriaPropsOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let node = ctx.query();

        // check attributes that belong only to HTML elements
        if node.is_element() {
            let attributes: Vec<_> = node
                .attributes()
                .iter()
                .filter_map(|attribute| {
                    let attribute = attribute.as_jsx_attribute()?;
                    let attribute_name =
                        attribute.name().ok()?.as_jsx_name()?.value_token().ok()?;
                    let name = attribute_name.text_trimmed();
                    if !name.starts_with("aria-") || AriaAttribute::from_str(name).is_ok() {
                        return None;
                    }
                    // A rename to an attribute that the element already has would repeat it.
                    let suggestion = AriaAttribute::closest_to(name)
                        .filter(|suggestion| node.find_attribute_by_name(suggestion.as_str()).is_none());
                    Some(InvalidAriaAttribute {
                        attribute: attribute.clone(),
                        name: attribute_name,
                        suggestion,
                    })
                })
                .collect();
            attributes
        } else {
            Vec::new()
        }
        .into_boxed_slice()
    }

    fn diagnostic(ctx: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let node = ctx.query();
        let diagnostic = RuleDiagnostic::new(
            rule_category!(),
            node.range(),
            markup! {
                "The element contains invalid ARIA attribute(s)"
            },
        ).detail(
            state.attribute.range(),
            markup! {
                    <Emphasis>{state.name.text_trimmed()}</Emphasis>" is not a valid ARIA attribute."
                },
        ).note(markup! {
            "Assistive technologies ignore ARIA attributes that do not exist, so the attribute has no effect. It is often a typo."
        });
        Some(match state.suggestion {
            Some(suggestion) => diagnostic.note(markup! {
                "Did you mean "<Emphasis>{suggestion.as_str()}</Emphasis>"?"
            }),
            None => diagnostic,
        })
    }

    fn action(ctx: &RuleContext<Self>, state: &Self::State) -> Option<JsRuleAction> {
        let mut mutation = ctx.root().begin();

        if let Some(suggestion) = state.suggestion {
            let new_name = JsSyntaxToken::new_detached(state.name.kind(), suggestion.as_str(), [], []);
            mutation.replace_token_transfer_trivia(state.name.clone(), new_name);
            return Some(JsRuleAction::new(
                ctx.metadata().action_category(ctx.category(), ctx.group()),
                ctx.metadata().applicability(),
                markup! { "Rename the attribute to "<Emphasis>{suggestion.as_str()}</Emphasis>"." }
                    .to_owned(),
                mutation,
            ));
        }

        mutation.remove_node(state.attribute.clone());

        Some(JsRuleAction::new(
            ctx.metadata().action_category(ctx.category(), ctx.group()),
            ctx.metadata().applicability(),

                markup! { "Remove the invalid "<Emphasis>"aria-*"</Emphasis>" attribute.
                Check the list of all "<Hyperlink href="https://developer.mozilla.org/en-US/docs/web/Accessibility/ARIA/Attributes#aria_attribute_types">"valid"</Hyperlink>" aria-* attributes." }
                    .to_owned(),
            mutation,
        ))
    }
}

pub struct InvalidAriaAttribute {
    /// The attribute whose name is not a valid ARIA attribute.
    attribute: JsxAttribute,
    /// The token of the attribute's name.
    name: JsSyntaxToken,
    /// The valid ARIA attribute that the name most likely misspells.
    suggestion: Option<AriaAttribute>,
}
