Feature: Base campaign logic

    Scenario: Basic campaign
        When we create a campaign named "test"
        Then the campaign is named "test"
        And the campaign has 0 characters
        And the campaign has 0 locations
        And the campaign has 0 chapters
        And the campaign has 0 items

    Scenario Outline: Chapters need characters
        Given a campaign named "test"
        And the campaign has <n> characters
        When we create a chapter "chapter01" with a random character
        Then the chapter "chapter01" <status> exists in the campaign

        Examples:
            |n|status |
            |0|doesn't|
            |1|does   |
            |4|does   |
