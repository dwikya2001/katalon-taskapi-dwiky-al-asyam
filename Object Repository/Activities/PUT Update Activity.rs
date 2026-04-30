<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>PUT Update Activity</name>
   <tag></tag>
   <elementGuidId>cf47ed70-7d02-45ca-95a9-ed2fad3c2a0a</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>true</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;id\&quot;: ${activityId},\n  \&quot;title\&quot;: \&quot;${activityTitle}\&quot;,\n  \&quot;dueDate\&quot;: \&quot;${dueDate}\&quot;,\n  \&quot;completed\&quot;: ${completed}\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>896ada4b-1431-49e7-94f1-a284ee1d40f2</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.4.3</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>PUT</restRequestMethod>
   <restUrl>${GlobalVariable.baseUrl}/Activities/${activityId}</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>&#x27;1&#x27;</defaultValue>
      <description></description>
      <id>ca62a295-ead1-4ae3-b9f3-96524659d5b3</id>
      <masked>false</masked>
      <name>activityId</name>
   </variables>
   <variables>
      <defaultValue>&#x27;Activity Updated by Katalon&#x27;</defaultValue>
      <description></description>
      <id>659e3174-d57a-41e6-84df-78607d45a455</id>
      <masked>false</masked>
      <name>activityTitle</name>
   </variables>
   <variables>
      <defaultValue>&#x27;2026-04-30T00:00:00.000Z&#x27;</defaultValue>
      <description></description>
      <id>fbef43cf-2008-4c55-89eb-e3d3b1763156</id>
      <masked>false</masked>
      <name>dueDate</name>
   </variables>
   <variables>
      <defaultValue>&#x27;true&#x27;</defaultValue>
      <description></description>
      <id>09c4dbcf-5d4b-4b30-acec-92ac98ee15b4</id>
      <masked>false</masked>
      <name>completed</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()
ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()

WS.verifyResponseStatusCode(response, 200)
WS.verifyElementPropertyValue(response, &#x27;id&#x27;, 1)
WS.verifyElementPropertyValue(response, &#x27;title&#x27;, &#x27;Activity Updated by Katalon&#x27;)
WS.verifyElementPropertyValue(response, &#x27;completed&#x27;, true)
</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
