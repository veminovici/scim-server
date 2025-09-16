#!/bin/bash

# SCIM Server API Test Script
# This script demonstrates the basic functionality of the SCIM server

BASE_URL="http://localhost:3000"

echo "=== SCIM Server API Test ==="
echo

# Test health check
echo "1. Testing health check..."
curl -s "$BASE_URL/health" | jq .
echo

# Test service provider config
echo "2. Getting service provider configuration..."
curl -s "$BASE_URL/ServiceProviderConfig" | jq .
echo

# Test schemas
echo "3. Getting schemas..."
curl -s "$BASE_URL/Schemas" | jq .
echo

# Test resource types
echo "4. Getting resource types..."
curl -s "$BASE_URL/ResourceTypes" | jq .
echo

# Create a user
echo "5. Creating a user..."
USER_RESPONSE=$(curl -s -X POST "$BASE_URL/Users" \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
    "userName": "john.doe",
    "name": {
      "givenName": "John",
      "familyName": "Doe"
    },
    "emails": [{
      "value": "john.doe@example.com",
      "primary": true
    }],
    "active": true
  }')

echo "$USER_RESPONSE" | jq .
USER_ID=$(echo "$USER_RESPONSE" | jq -r '.id')
echo "Created user with ID: $USER_ID"
echo

# Get the user
echo "6. Getting the user..."
curl -s "$BASE_URL/Users/$USER_ID" | jq .
echo

# Update the user
echo "7. Updating the user..."
curl -s -X PUT "$BASE_URL/Users/$USER_ID" \
  -H "Content-Type: application/scim+json" \
  -d "{
    \"schemas\": [\"urn:ietf:params:scim:schemas:core:2.0:User\"],
    \"id\": \"$USER_ID\",
    \"userName\": \"john.doe\",
    \"name\": {
      \"givenName\": \"John\",
      \"familyName\": \"Doe\"
    },
    \"emails\": [{
      \"value\": \"john.doe@example.com\",
      \"primary\": true
    }],
    \"active\": false
  }" | jq .
echo

# List users
echo "8. Listing users..."
curl -s "$BASE_URL/Users" | jq .
echo

# Search users
echo "9. Searching users..."
curl -s -X POST "$BASE_URL/Users/.search" \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:SearchRequest"],
    "filter": "userName eq \"john.doe\"",
    "startIndex": 1,
    "count": 10
  }' | jq .
echo

# Create a group
echo "10. Creating a group..."
GROUP_RESPONSE=$(curl -s -X POST "$BASE_URL/Groups" \
  -H "Content-Type: application/scim+json" \
  -d "{
    \"schemas\": [\"urn:ietf:params:scim:schemas:core:2.0:Group\"],
    \"displayName\": \"Developers\",
    \"members\": [{
      \"value\": \"$USER_ID\",
      \"display\": \"John Doe\"
    }]
  }")

echo "$GROUP_RESPONSE" | jq .
GROUP_ID=$(echo "$GROUP_RESPONSE" | jq -r '.id')
echo "Created group with ID: $GROUP_ID"
echo

# Get the group
echo "11. Getting the group..."
curl -s "$BASE_URL/Groups/$GROUP_ID" | jq .
echo

# List groups
echo "12. Listing groups..."
curl -s "$BASE_URL/Groups" | jq .
echo

# Search groups
echo "13. Searching groups..."
curl -s -X POST "$BASE_URL/Groups/.search" \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:SearchRequest"],
    "filter": "displayName co \"Developer\"",
    "startIndex": 1,
    "count": 10
  }' | jq .
echo

# Delete the group
echo "14. Deleting the group..."
curl -s -X DELETE "$BASE_URL/Groups/$GROUP_ID"
echo "Group deleted"
echo

# Delete the user
echo "15. Deleting the user..."
curl -s -X DELETE "$BASE_URL/Users/$USER_ID"
echo "User deleted"
echo

echo "=== Test completed ==="
