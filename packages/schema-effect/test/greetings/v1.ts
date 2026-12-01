// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.
import { Schema } from "effect";

const Person_name = Schema.String.annotate({ "description": "The name of the one greeted: a capital letter, then lowercase letters." }).check(Schema.isMaxCodePoints(40).annotate({ "expected": "a string with at most 40 code points" })).check(Schema.isPattern(new globalThis.RegExp("^[A-Z][a-z]+$", "u")).annotate({ "expected": "a string matching the RegExp ^[A-Z][a-z]+$", "identifier": "person_name" }));
type Person_name = string;

export const GreetAnswer = Schema.Struct({ "greeting": Schema.String.check(Schema.isMinLength(1).annotate({ "expected": "a value with a length of at least 1" })).check(Schema.isMaxCodePoints(200).annotate({ "expected": "a string with at most 200 code points" })), "name": Person_name }).annotate({ "description": "The greeting given." });

export const GreetRequest = Schema.Struct({ "language": Schema.optionalKey(Schema.Literals(["en", "fr", "de"])), "name": Person_name }).annotate({ "description": "An ask for a greeting." });
