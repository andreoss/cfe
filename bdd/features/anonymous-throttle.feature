Feature: Strangers share one throttle
  A board that welcomes strangers keeps one account for them all, so they
  share its standing and its clock. On a board that holds back a new
  account, the second thing written by any stranger is held back from
  every stranger, not only from the one who wrote first.

  Background:
    Given the board is answering
    And the board welcomes strangers

  Scenario: One stranger writing twice in a row is held back
    Given there is a subject to read
    When a stranger adds a remark
    Then the remark is on the subject
    When another stranger adds a remark
    Then that stranger is asked to wait
