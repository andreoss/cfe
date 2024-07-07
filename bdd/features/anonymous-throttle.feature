Feature: Strangers are not throttled as one
  A board that welcomes strangers keeps one account for them all, so a
  limit counted per account would be a limit on the board rather than on
  a person. What one stranger writes does not hold back the next. The
  limit counted per address still holds, and that one is per person.

  Background:
    Given the board is answering
    And the board welcomes strangers

  Scenario: One stranger's writing does not hold back the next
    Given there is a subject to read
    When a stranger adds a remark
    Then the remark is on the subject
    When another stranger adds a remark
    Then that remark is on the subject too
