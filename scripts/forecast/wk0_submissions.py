"""Question-bound external submissions to the WK0 forecast ledger (BD-132)."""
import copy
import re

import forl_forecast as ff


SCHEMA = "forl.forecast.submission.v1"
FIELDS = {"schema", "template", "author", "model", "dist"}


def validate(submission):
    ff._need(submission, FIELDS, "$")
    if set(submission) != FIELDS or submission["schema"] != SCHEMA:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="expected a forecast submission v1")
    if not isinstance(submission["template"], str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", submission["template"]):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="template must name a registration commitment")
    if not isinstance(submission["model"], str) or not submission["model"].strip():
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="model must describe the submitted forecast")
    ff.canonical(submission)
    ff.check_author(submission["author"])
    ff.check_no_personal_data(submission)
    ff.check_dist(submission["dist"])
    return ff.b3(SCHEMA.encode() + ff.canonical(submission))


def draft(submission, template):
    """Inherit the frozen question and companion set, replacing only the author's forecast.

    The common input context is the template's archived context. A supplied model
    description records the entrant's method without asserting its computational
    reproduction or inheriting the template model's point, history or sample size.
    """
    digest = validate(submission)
    body = copy.deepcopy({k: v for k, v in template.items() if k not in ff.LEDGER_ASSIGNED | {"replaces"}})
    body["author"] = copy.deepcopy(submission["author"])
    body["dist"] = copy.deepcopy(submission["dist"])
    model = template["segment"]["model"]
    period = "month" if template["segment"]["family"] in ("F4", "F6") else "week"
    body["segment"]["model"] = {"method": submission["model"], f"target_{period}": model[f"target_{period}"],
                                  f"horizon_{period}s": model[f"horizon_{period}s"]}
    body["segment"]["submission"] = {"digest": digest, "template": submission["template"],
                                      "inputs_role": "common_template_context"}
    return body


def verify(body, template):
    """Reconstruct the submission identity and verify every inherited field on replay or retry."""
    try:
        marker = body["segment"]["submission"]
        submitted = {"schema": SCHEMA, "template": marker["template"], "author": body["author"],
                     "model": body["segment"]["model"]["method"], "dist": body["dist"]}
        expected = draft(submitted, template)
        # An earlier availability discovered at submission is an additional cutoff.
        if "first_availability" in body:
            when = ff.epoch(body["first_availability"])
            if "first_availability" in template and when > ff.epoch(template["first_availability"]):
                raise ValueError("submission relaxed its template cutoff")
            expected["first_availability"] = body["first_availability"]
        actual = {k: v for k, v in body.items() if k not in ff.LEDGER_ASSIGNED}
        if actual != expected:
            raise ValueError("submission differs from frozen template or submitted distribution")
    except (KeyError, TypeError, ValueError) as exc:
        raise ff.Refused(505, "digest_mismatch", 8, detail="submission binding differs") from exc
    return expected["segment"]["submission"]["digest"]
