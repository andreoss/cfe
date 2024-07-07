Feature: A board that welcomes strangers
  A board may be set to let a reader write without an account. What a
  stranger writes is there afterwards under the one name the board keeps
  for them all, and a new subject waits for a moderator as anybody
  else's would. What belongs to an account is still only for one.

  Background:
    Given the board is answering
    And the board welcomes strangers

  Scenario: A stranger adds a remark
    Given there is a subject to read
    When a stranger adds a remark
    Then the remark is on the subject
    And the remark is under the name the board keeps for strangers

  Scenario: A stranger starts a subject
    When a stranger starts a subject
    Then the board takes the subject
    And the subject is under the name the board keeps for strangers
    And the subject waits for a moderator

  Scenario: A stranger may not change what was written
    Given there is a subject to read
    When a stranger tries to change the subject
    Then the change is refused

  Scenario: A stranger may not read what belongs to an account
    When a stranger asks for the bookmarks
    Then the ask is refused
