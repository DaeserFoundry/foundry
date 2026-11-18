Feature: Base campaign logic
    Background:
        Given a campaign named "test"

    Scenario: Basic campaign
        Then the campaign is named "test"
        And the campaign has 0 characters
        And the campaign has 0 locations
        And the campaign has 0 chapters
        And the campaign has 0 items

    Scenario Outline: Chapters need characters
        Given the campaign has <nb> characters
        When we create a chapter "chapter01" with a random character
        Then the chapter "chapter01" <status> exists in the campaign
        And the chapter "chapter01" has <ns> scene

        Examples:
            |nb|status |ns|
            |0 |doesn't|0 |
            |1 |does   |1 |
            |4 |does   |1 |

    Scenario: Character homonyms are allowed
        Given the campaign has a character named "Billy"
        When we add a character named "Billy" to the campaign
        Then the campaign has 2 characters
        And the campaign has 2 "Billy" characters
