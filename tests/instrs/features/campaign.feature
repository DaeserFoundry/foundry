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
        Then the insertion <status> crash

        Examples:
            |nb|status|ns|
            |0 |did   |0 |
            |1 |didn't|1 |
            |4 |didn't|1 |

    Scenario: Character homonyms are outlawed
        Given the campaign has a character named "Billy"
        When we try to add a character named "Billy" to the campaign
        Then the insertion crashed
        And the campaign has a "Billy" character

    Scenario Outline: Items don't need to be linked to characters
        Given the campaign has <nb> characters
        When we add a misc item named "Spoon" to the campaign
        Then the campaign does have a "Spoon" item

        Examples:
            |nb|
            |0 |
            |1 |
            |4 |

    Scenario Outline: Item names can't be duplicated
        Given the campaign has a <category> item named "Fork"
        When we add a <category> item named "Fork" to the campaign
        Then the insertion crashed

        Examples:
            |category|
            |misc    |
            |weapon  |
            |armor   |
            |artifact|
