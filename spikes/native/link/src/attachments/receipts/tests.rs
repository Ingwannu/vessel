use super::*;
use vessel_proto::{
    ContentBlock, SessionId,
    timeline::{ClientMessageId, PromptReceiptBinding, SubmitPrompt},
};

#[test]
fn only_an_exact_accepted_start_receipt_can_reconcile_original_input() {
    let preceding = ProtocolVersion::new(51);
    let supported = ProtocolVersion::new(52);
    let query = ObservePromptReceipt {
        request: SubmitPrompt {
            session: SessionId::random(),
            message: ClientMessageId::random(),
            content: vec![ContentBlock::Text {
                text: "synthetic prompt".to_owned(),
            }],
            delivery: SubmissionDelivery::Start,
            native_command: None,
        },
    };
    let receipt = PromptReceipt {
        message: query.request.message.clone(),
        accepted: SubmissionAcceptedKind::Prompt {
            disposition: PromptDisposition::Started,
        },
    };
    assert_eq!(
        observed(
            &query,
            &ObservePromptReceiptReply::OutcomeUnknown {
                message: receipt.message.clone()
            }
        ),
        None
    );
    assert_eq!(
        observed(
            &query,
            &ObservePromptReceiptReply::Unobserved {
                message: receipt.message.clone()
            }
        ),
        None
    );
    assert_eq!(
        observed(
            &query,
            &ObservePromptReceiptReply::Accepted {
                receipt: receipt.clone(),
                binding: PromptReceiptBinding::Unobserved,
            }
        ),
        Some(Delivered::Started)
    );
    assert_eq!(
        observed(
            &query,
            &ObservePromptReceiptReply::Accepted {
                receipt: PromptReceipt {
                    message: ClientMessageId::random(),
                    ..receipt
                },
                binding: PromptReceiptBinding::Unobserved,
            }
        ),
        None
    );
    assert_eq!(
        identified_delivery(Delivery::Start, preceding, Some(supported)),
        None
    );
    assert_eq!(identified_delivery(Delivery::Start, supported, None), None);
    assert_eq!(
        identified_delivery(Delivery::Queue, supported, Some(supported)),
        None
    );
    assert_eq!(
        identified_delivery(Delivery::Start, supported, Some(supported)),
        Some(SubmissionDelivery::Start)
    );
}
