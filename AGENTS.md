# SigmaOS-onlyoffice — Agent Guidelines

## Component Purpose
OnlyOffice Document Server integration for validating document sessions and building editor configuration payloads.

## Principles Applied
- Single Responsibility
- Error Handling
- Memory Safety
- Safe Concurrency

## Do Not
- Use unsafe code
- Hardcode credentials
- Skip error handling

## Testing
Run: cargo test
